use std::future::Future;
use std::sync::Arc;

use aws_config::meta::region::RegionProviderChain;
use aws_config::{BehaviorVersion, Region};
use aws_sdk_s3::operation::get_object::GetObjectError;
use aws_sdk_s3::Client;

use crate::{safe_object_key, AdapterError, ObjectStore};

pub const DEFAULT_MAX_OBJECT_BYTES: usize = 8 * 1024 * 1024;

/// ObjectStore de solo lectura para artefactos y casos reservados en S3.
#[derive(Clone)]
pub struct S3ObjectStore {
    client: Client,
    bucket: String,
    prefix: String,
    max_object_bytes: usize,
}

impl S3ObjectStore {
    pub fn new(
        client: Client,
        bucket: impl Into<String>,
        prefix: impl Into<String>,
        max_object_bytes: usize,
    ) -> Result<Self, AdapterError> {
        let bucket = bucket.into();
        let prefix = prefix.into().trim_matches('/').to_owned();
        if bucket.trim().is_empty()
            || max_object_bytes == 0
            || (!prefix.is_empty() && !safe_object_key(&prefix))
        {
            return Err(AdapterError::InvalidConfiguration);
        }
        Ok(Self {
            client,
            bucket,
            prefix,
            max_object_bytes,
        })
    }

    /// Construye el cliente con la cadena estándar de credenciales de AWS.
    /// `AWS_REGION`, si existe, tiene prioridad sobre el proveedor por defecto.
    pub fn from_env(
        bucket: impl Into<String>,
        prefix: impl Into<String>,
        max_object_bytes: usize,
    ) -> Result<Self, AdapterError> {
        let region = std::env::var("AWS_REGION")
            .ok()
            .map(Region::new)
            .map(RegionProviderChain::first_try);
        let bucket = bucket.into();
        let prefix = prefix.into();
        run_async(async move {
            let mut loader = aws_config::defaults(BehaviorVersion::latest());
            if let Some(region) = region {
                loader = loader.region(region.or_default_provider());
            }
            let config = loader.load().await;
            Self::new(Client::new(&config), bucket, prefix, max_object_bytes)
        })
    }

    fn object_key(&self, key: &str) -> Result<String, AdapterError> {
        if !safe_object_key(key) {
            return Err(AdapterError::InvalidKey);
        }
        let full_key = if self.prefix.is_empty() {
            key.to_owned()
        } else {
            format!("{}/{}", self.prefix, key)
        };
        if safe_object_key(&full_key) {
            Ok(full_key)
        } else {
            Err(AdapterError::InvalidKey)
        }
    }
}

impl ObjectStore for S3ObjectStore {
    fn get_bytes(&self, key: &str) -> Result<Option<Vec<u8>>, AdapterError> {
        let object_key = self.object_key(key)?;
        let client = Arc::new(self.client.clone());
        let bucket = self.bucket.clone();
        let max_object_bytes = self.max_object_bytes;
        run_async(async move {
            let response = match client
                .get_object()
                .bucket(bucket)
                .key(object_key)
                .send()
                .await
            {
                Ok(response) => response,
                Err(error) => {
                    if error
                        .as_service_error()
                        .is_some_and(|service| matches!(service, GetObjectError::NoSuchKey(_)))
                    {
                        return Ok(None);
                    }
                    return Err(AdapterError::Aws);
                }
            };
            if response
                .content_length()
                .is_some_and(|length| length < 0 || length as usize > max_object_bytes)
            {
                return Err(AdapterError::ObjectTooLarge);
            }
            let bytes = response
                .body
                .collect()
                .await
                .map_err(|_| AdapterError::Aws)?
                .into_bytes()
                .to_vec();
            if bytes.len() > max_object_bytes {
                return Err(AdapterError::ObjectTooLarge);
            }
            Ok(Some(bytes))
        })
    }
}

fn run_async<F>(future: F) -> F::Output
where
    F: Future,
{
    if let Ok(handle) = tokio::runtime::Handle::try_current() {
        tokio::task::block_in_place(|| handle.block_on(future))
    } else {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("runtime AWS disponible")
            .block_on(future)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_traversal_before_calling_s3() {
        let sdk_config = aws_config::SdkConfig::builder()
            .behavior_version(BehaviorVersion::latest())
            .build();
        let store =
            S3ObjectStore::new(Client::new(&sdk_config), "bucket", "cases", 32).expect("store");
        assert!(matches!(
            store.get_bytes("../secret"),
            Err(AdapterError::InvalidKey)
        ));
    }

    /// Documentación manual, no smoke test de fidelidad del emulador.
    ///
    /// Para probar localmente: configure un cliente S3 con endpoint
    /// `https://127.0.0.1:9297`, use el certificado autofirmado que requiere
    /// ese emulador y apunte credenciales ficticias al proceso local. Esta
    /// prueba está ignorada deliberadamente: no hace red ni valida paridad AWS.
    #[test]
    #[ignore]
    fn local_emulator_example() {}
}
