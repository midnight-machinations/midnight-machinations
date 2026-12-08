/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_WS_ADDRESS: string
  readonly VITE_VERSION?: string
  /** `YYYY-MM-DD`, set by vite.config.ts on `vite build`. */
  readonly VITE_UPDATE_DATE?: string
}

interface ImportMeta {
  readonly env: ImportMetaEnv
}
