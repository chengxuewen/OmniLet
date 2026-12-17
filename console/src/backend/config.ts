export interface ConsoleConfig {
  signerUrl: string
  signerToken: string
  signerKeyId: string
  signerPublicKeyB64: string
  objectStoreDir: string
  cdnBaseUrl: string
  staticDir?: string
}

export function loadConfigFromEnv(): ConsoleConfig {
  return {
    signerUrl: process.env.OMNILET_SIGNER_URL ?? '',
    signerToken: process.env.OMNILET_SIGNER_TOKEN ?? '',
    signerKeyId: process.env.OMNILET_SIGNER_KEY_ID ?? '',
    signerPublicKeyB64: process.env.OMNILET_SIGNER_PUBLIC_KEY_B64 ?? '',
    objectStoreDir: process.env.OMNILET_OBJECT_STORE_DIR ?? '',
    cdnBaseUrl: process.env.OMNILET_CDN_BASE_URL ?? '',
    staticDir: process.env.OMNILET_STATIC_DIR,
  }
}
