import { defineConfig, devices } from '@playwright/test'
import path from 'node:path'

const repoRoot = path.resolve('..')

export default defineConfig({
  testDir: './e2e',
  fullyParallel: false,
  workers: 1,
  expect: { timeout: 10_000 }, // la primera petición a la API en frío puede tardar más de 5 s
  reporter: [['list']],
  use: {
    baseURL: 'http://127.0.0.1:4173',
    ...devices['Desktop Chrome'],
    screenshot: 'only-on-failure',
  },
  webServer: [
    {
      command: 'cargo lambda watch -P 9000 -p vitalgraph-api',
      cwd: repoRoot,
      url: 'http://127.0.0.1:9000/api/cases/case-irregular',
      timeout: 120_000,
      reuseExistingServer: false,
      env: {
        VITALGRAPH_CASES_DIR: path.join(repoRoot, 'data', 'cases'),
        VITALGRAPH_MODEL_PATH: path.join(repoRoot, 'artifacts', 'model.json'),
      },
    },
    {
      command: 'pnpm preview --host 127.0.0.1 --port 4173',
      url: 'http://127.0.0.1:4173',
      timeout: 30_000,
      reuseExistingServer: false,
      env: {},
    },
  ],
})
