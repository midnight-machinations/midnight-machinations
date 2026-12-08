import { defineConfig, loadEnv } from 'vite'
import react from '@vitejs/plugin-react'

// https://vite.dev/config/
export default defineConfig(({ command, mode }) => {
  // CLIENT_PORT can be set in .env.local, e.g. to run several git worktrees at once
  const env = loadEnv(mode, process.cwd(), '')

  // The version must match the server's, which the deploy workflow sets to the
  // commit hash. Cloudflare Pages provides CF_PAGES_COMMIT_SHA to every build.
  const version = env.VITE_VERSION || env.CF_PAGES_COMMIT_SHA
  // Shown on the main menu. Only for display, so it doesn't need to match the server.
  const updateDate = command === 'build' ? new Date().toISOString().slice(0, 10) : undefined

  return {
    plugins: [react()],
    define: {
      ...(version && { 'import.meta.env.VITE_VERSION': JSON.stringify(version) }),
      ...(updateDate && { 'import.meta.env.VITE_UPDATE_DATE': JSON.stringify(updateDate) }),
    },
    // AudioWorklet has import.meta.url but no WorkerGlobalScope/self.location.
    worker: { format: 'es' },
    server: {
      port: Number(env.CLIENT_PORT) || 3000,
      open: true
    },
    build: {
      outDir: 'build',
      sourcemap: false
    }
  }
})
