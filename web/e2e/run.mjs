import { spawnSync } from 'node:child_process'

const command = 'pnpm'
const environment = { ...process.env, VITE_API_BASE_URL: 'http://127.0.0.1:9000' }

for (const args of [['build'], ['exec', 'playwright', 'test']]) {
  const result = spawnSync(command, args, {
    stdio: 'inherit', env: environment, shell: process.platform === 'win32',
  })
  if (result.error) throw result.error
  if (result.status !== 0) process.exit(result.status ?? 1)
}
