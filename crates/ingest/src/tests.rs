use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

use vitalgraph_exam_ecg::EcgFeatures;

use crate::{
    extract::{extract, ExtractOptions},
    mat::parse_mat_bytes,
    output::{OutputWriter, CLASSES_HEADER, FEATURES_HEADER},
    reference::parse_reference_csv,
    wfdb::{parse_header, read_record},
};

static TEMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

#[test]
fn lee_mat_level_4_little_endian_val() {
    let bytes = mat_bytes(&[1, -2, 300]);
    let values = parse_mat_bytes(&bytes, Path::new("fixture.mat")).expect("MAT válido");
    assert_eq!(values, vec![1, -2, 300]);
}

#[test]
fn rechaza_mat_truncado() {
    let mut bytes = mat_bytes(&[1, 2]);
    bytes.pop();
    let error = parse_mat_bytes(&bytes, Path::new("truncated.mat")).expect_err("debe fallar");
    assert!(error.to_string().contains("tamaño"));
}

#[test]
fn rechaza_tipo_mat_incorrecto() {
    let mut bytes = mat_bytes(&[1]);
    bytes[0..4].copy_from_slice(&20_i32.to_le_bytes());
    let error = parse_mat_bytes(&bytes, Path::new("wrong-type.mat")).expect_err("debe fallar");
    assert!(error.to_string().contains("tipo de dato 20"));
}

#[test]
fn parsea_header_wfdb_y_escala_a_mv() {
    let header = parse_header(
        "A00001 1 300 3\nA00001.mat 16+24 1000/mV 16 0 -127 0 0 ECG\n",
        Path::new("A00001.hea"),
    )
    .expect("header válido");
    assert_eq!(header.samples, 3);
    assert_eq!(header.sampling_hz, 300.0);
    assert_eq!(header.gain_per_mv, 1000.0);
}

#[test]
fn rechaza_clase_desconocida() {
    let error = parse_reference_csv("A00001,X\n", Path::new("REFERENCE.csv"))
        .expect_err("clase desconocida debe fallar");
    assert!(error.to_string().contains("clase desconocida"));
}

#[test]
fn escribe_csv_con_orden_de_columnas_contrato() {
    let dir = temp_dir("headers");
    let mut output = OutputWriter::create(&dir).expect("crear salidas");
    let features = EcgFeatures {
        mean_rr_seconds: Some(1.0),
        sdnn_seconds: Some(0.1),
        rmssd_seconds: Some(0.2),
        coefficient_of_variation: Some(0.1),
        pnn50: Some(0.3),
        ..EcgFeatures::default()
    };
    output
        .write_feature("A00001", 1, &features)
        .expect("feature");
    output
        .write_class_with_noise_ratio("A00001", crate::RecordClass::Atrial, 0.9, true, None, None)
        .expect("class");
    let summary = crate::Summary {
        by_class: Default::default(),
        totals: Default::default(),
    };
    output.finish(&dir, &summary).expect("terminar salida");
    let feature_header = fs::read_to_string(dir.join("features.csv")).expect("features.csv");
    let class_header = fs::read_to_string(dir.join("classes.csv")).expect("classes.csv");
    assert_eq!(feature_header.lines().next(), Some(FEATURES_HEADER));
    assert_eq!(class_header.lines().next(), Some(CLASSES_HEADER));
    remove_temp(&dir);
}

#[test]
fn extracta_lote_y_escribe_classes_para_error_de_entrada() {
    let dir = temp_dir("extract");
    let out = dir.join("out");
    fs::write(dir.join("REFERENCE.csv"), "A00001,N\nA00002,A\n").expect("reference");
    write_record(&dir, "A00001", &[100, 200, 100], 3);
    fs::write(
        dir.join("A00002.hea"),
        "A00002 1 300 3\nA00002.mat 16 1000/mV\n",
    )
    .expect("header");
    let summary = extract(&ExtractOptions {
        dir: dir.clone(),
        out: out.clone(),
        limit: None,
    })
    .expect("extract no debe abortar por registro inválido");
    assert_eq!(summary.totals.read, 2);
    assert_eq!(summary.totals.abstained, 2);
    let classes = fs::read_to_string(out.join("classes.csv")).expect("classes");
    assert_eq!(classes.lines().count(), 3);
    remove_temp(&dir);
}

#[test]
#[ignore = "requiere CHALLENGE2017_DIR apuntando al dataset local"]
fn recorre_primeros_50_registros_reales() {
    let dir = std::env::var_os("CHALLENGE2017_DIR")
        .map(PathBuf::from)
        .expect("dataset");
    let references =
        crate::reference::read_reference(&dir.join("REFERENCE.csv")).expect("reference");
    for reference in references.iter().take(50) {
        let record = read_record(&dir, &reference.id).expect("registro real");
        assert_eq!(record.signal_mv.len(), 9000);
        assert_eq!(record.sampling_hz, 300.0);
    }
}

fn mat_bytes(values: &[i16]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(24 + values.len() * 2);
    bytes.extend_from_slice(&30_i32.to_le_bytes());
    bytes.extend_from_slice(&1_i32.to_le_bytes());
    bytes.extend_from_slice(&(values.len() as i32).to_le_bytes());
    bytes.extend_from_slice(&0_i32.to_le_bytes());
    bytes.extend_from_slice(&4_i32.to_le_bytes());
    bytes.extend_from_slice(b"val\0");
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

fn write_record(dir: &Path, id: &str, values: &[i16], samples: usize) {
    fs::write(
        dir.join(format!("{id}.hea")),
        format!("{id} 1 300 {samples}\n{id}.mat 16 1000/mV\n"),
    )
    .expect("header");
    fs::write(dir.join(format!("{id}.mat")), mat_bytes(values)).expect("MAT");
}

fn temp_dir(name: &str) -> PathBuf {
    let number = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "vitalgraph-ingest-{name}-{}-{number}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn remove_temp(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
}
