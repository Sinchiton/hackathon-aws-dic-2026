# VitalGraph web

The web client calls the Rust API at `VITE_API_BASE_URL` using `GET /cases/{id}`.
Only the allowlisted case IDs are requested. If the variable is missing or the API
returns an error (including 404 or a network failure), the UI uses the checked-in
synthetic fixtures and displays a visible “Datos de ejemplo” notice.

For local development, create an uncommitted `web/.env.local` file:

```text
VITE_API_BASE_URL=http://localhost:3000
```

Do not commit `.env` files, credentials, API keys, or tokens. The frontend does not
contain AWS credentials and does not upload ECG data. This interface is research-only:
it presents raw model scores and evidence for human review, not diagnosis or treatment.

Commands:

```text
pnpm install
pnpm typecheck
pnpm test
```
