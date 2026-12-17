import { createHash } from 'node:crypto'

export interface ManifestFileInput {
  path: string
  hash: string
  size: number
}

export function validVersion(version: string): boolean {
  return /^\d+\.\d+\.\d+$/.test(version)
}

export function validAppId(appId: string): boolean {
  return /^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$/.test(appId)
}

export function safeRelPath(path: string): boolean {
  if (!path || path.startsWith('/') || path.includes('\\') || path.includes('\0')) return false
  const parts = path.split('/')
  return parts.every((part) => part.length > 0 && part !== '.' && part !== '..')
}

export function buildManifestBytes(
  appId: string,
  packageVersion: string,
  minEngineVersion: string,
  files: ManifestFileInput[],
): Buffer {
  const sorted = [...files].sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0))
  const manifest = {
    schemaVersion: 1,
    appId,
    minEngineVersion,
    packageVersion,
    files: sorted.map((file) => ({ path: file.path, hash: file.hash, size: file.size })),
  }
  return Buffer.from(`${JSON.stringify(manifest, null, 2)}\n`, 'utf8')
}

export function bucketDevice(appId: string, version: string, deviceId: string): number {
  const digest = createHash('sha256').update(`${appId}:${version}:${deviceId}`).digest()
  const value = digest.readBigUInt64BE(0) % 100n
  return Number(value)
}

export interface ReleaseStateView {
  appId: string
  stableVersion: string | null
  previousVersion: string | null
  canaryVersion: string | null
  canaryPercent: number
  canaryDevices: string[]
}

export function selectRelease(
  state: ReleaseStateView,
  deviceId: string | undefined,
): { version: string; channel: 'stable' | 'canary' } | null {
  if (!deviceId) {
    return state.stableVersion ? { version: state.stableVersion, channel: 'stable' } : null
  }
  if (state.canaryVersion) {
    const allowed = state.canaryDevices.includes(deviceId)
    const bucket = bucketDevice(state.appId, state.canaryVersion, deviceId)
    if (allowed || bucket < state.canaryPercent) {
      return { version: state.canaryVersion, channel: 'canary' }
    }
  }
  return state.stableVersion ? { version: state.stableVersion, channel: 'stable' } : null
}
