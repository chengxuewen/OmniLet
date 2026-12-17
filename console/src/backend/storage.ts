import { randomBytes } from 'node:crypto'
import { mkdir, rename, rm, writeFile } from 'node:fs/promises'
import { dirname, join, resolve, sep } from 'node:path'
import { AppError } from './errors'
import { safeRelPath, validAppId, validVersion } from './release'

export interface PublishFile {
  path: string
  content: Buffer
}

export interface PublishInput {
  rootDir: string
  appId: string
  version: string
  manifestBytes: Buffer
  manifestSigBytes: Buffer
  files: PublishFile[]
}

export interface PackageUrls {
  packageBaseUrl: string
  manifestUrl: string
}

function validateSegment(value: string, check: (v: string) => boolean, label: string): void {
  if (!check(value)) throw new AppError('INVALID_PATH', 400, `invalid ${label}`)
}

export function packageBaseUrl(cdnBaseUrl: string, appId: string, version: string): string {
  return `${cdnBaseUrl.replace(/\/+$/, '')}/${appId}/${version}`
}

export async function writePublishedPackage(
  input: PublishInput,
  cdnBaseUrl: string,
): Promise<PackageUrls> {
  const { rootDir, appId, version, manifestBytes, manifestSigBytes, files } = input
  validateSegment(appId, validAppId, 'appId')
  validateSegment(version, validVersion, 'version')
  if (!rootDir) throw new AppError('OBJECT_STORE_NOT_CONFIGURED', 500, 'object store is not configured')
  const root = resolve(rootDir)
  const finalDir = resolve(root, appId, version)
  if (!finalDir.startsWith(`${root}${sep}`)) throw new AppError('INVALID_PATH', 400, 'unsafe object path')
  const tempDir = join(root, `.tmp-${randomBytes(8).toString('hex')}`)
  try {
    await mkdir(tempDir, { recursive: true })
    const write = async (rel: string, content: Buffer) => {
      if (!safeRelPath(rel)) throw new AppError('INVALID_PATH', 400, `unsafe path ${rel}`)
      const target = resolve(tempDir, rel)
      if (!target.startsWith(`${tempDir}${sep}`)) {
        throw new AppError('INVALID_PATH', 400, `unsafe path ${rel}`)
      }
      await mkdir(dirname(target), { recursive: true })
      await writeFile(target, content)
    }
    await write('manifest.json', manifestBytes)
    await write('manifest.sig', manifestSigBytes)
    for (const file of files) {
      if (file.path === 'manifest.json' || file.path === 'manifest.sig') {
        throw new AppError('INVALID_PATH', 400, 'package must not contain reserved manifest paths')
      }
      await write(file.path, file.content)
    }
    await mkdir(dirname(finalDir), { recursive: true })
    try {
      await rename(tempDir, finalDir)
    } catch (error) {
      const existing = error as NodeJS.ErrnoException
      if (existing.code === 'EEXIST' || existing.code === 'ENOTEMPTY') {
        throw new AppError('OBJECT_EXISTS', 409, 'published object already exists')
      }
      throw error
    }
  } catch (error) {
    await rm(tempDir, { recursive: true, force: true }).catch(() => undefined)
    throw error
  }
  return {
    packageBaseUrl: packageBaseUrl(cdnBaseUrl, appId, version),
    manifestUrl: `${packageBaseUrl(cdnBaseUrl, appId, version)}/manifest.json`,
  }
}

export async function writeDisableList(
  rootDir: string,
  cdnBaseUrl: string,
  appId: string,
  body: Buffer,
  signature: Buffer,
): Promise<{ disableListUrl: string; disableListSigUrl: string }> {
  validateSegment(appId, validAppId, 'appId')
  if (!rootDir) throw new AppError('OBJECT_STORE_NOT_CONFIGURED', 500, 'object store is not configured')
  const root = resolve(rootDir)
  const appDir = resolve(root, appId)
  if (!appDir.startsWith(`${root}${sep}`)) throw new AppError('INVALID_PATH', 400, 'unsafe object path')
  await mkdir(appDir, { recursive: true })
  const tempBody = join(appDir, `.disable-${randomBytes(6).toString('hex')}.json`)
  const tempSig = `${tempBody}.sig`
  const bodyPath = join(appDir, 'disable-list.json')
  const sigPath = `${bodyPath}.sig`
  try {
    await writeFile(tempBody, body)
    await writeFile(tempSig, signature)
    await rename(tempBody, bodyPath)
    await rename(tempSig, sigPath)
  } finally {
    await rm(tempBody, { force: true }).catch(() => undefined)
    await rm(tempSig, { force: true }).catch(() => undefined)
  }
  const base = `${cdnBaseUrl.replace(/\/+$/, '')}/${appId}`
  return {
    disableListUrl: `${base}/disable-list.json`,
    disableListSigUrl: `${base}/disable-list.json.sig`,
  }
}
