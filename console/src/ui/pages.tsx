import { useEffect, useState, type FormEvent } from 'react'
import {
  ApiError,
  approveReview,
  createApp,
  createVersion,
  deleteApp,
  disableVersion,
  getApp,
  getKeyConfig,
  listApps,
  listAudit,
  listReviews,
  listVersions,
  login,
  promoteCanary,
  publishVersion,
  rejectReview,
  rollbackApp,
  saveKeyConfig,
  submitVersion,
  updateApp,
  type AppSummary,
  type AuditEvent,
  type KeyConfig,
  type ReviewItem,
  type User,
  type VersionSummary,
} from './api'

function errorText(error: unknown): string {
  if (error instanceof ApiError) return `${error.message} (${error.code})`
  return error instanceof Error ? error.message : 'Unexpected error'
}

function bytesToBase64(bytes: Uint8Array): string {
  let binary = ''
  for (const byte of bytes) binary += String.fromCharCode(byte)
  return btoa(binary)
}

async function filesToPayload(files: FileList | null): Promise<Array<{ path: string; contentBase64: string }>> {
  const list = Array.from(files ?? [])
  const out: Array<{ path: string; contentBase64: string }> = []
  for (const file of list) {
    const bytes = new Uint8Array(await file.arrayBuffer())
    out.push({ path: file.name, contentBase64: bytesToBase64(bytes) })
  }
  return out
}

export function LoginPage({
  onLogin,
}: {
  onLogin: (user: User, csrfToken: string) => void
}) {
  const [username, setUsername] = useState('')
  const [password, setPassword] = useState('')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)

  const submit = async (event: FormEvent) => {
    event.preventDefault()
    setError('')
    setBusy(true)
    try {
      const result = await login(username, password)
      onLogin(result.user, result.csrfToken)
    } catch (err) {
      setError(errorText(err))
    } finally {
      setBusy(false)
    }
  }

  return (
    <main className="login-wrap">
      <h1>OmniLet Console</h1>
      <form className="stack" aria-label="Sign in" onSubmit={submit}>
        <div className="field">
          <label htmlFor="login-username">Username</label>
          <input
            id="login-username"
            name="username"
            autoComplete="username"
            required
            value={username}
            onChange={(event) => setUsername(event.target.value)}
          />
        </div>
        <div className="field">
          <label htmlFor="login-password">Password</label>
          <input
            id="login-password"
            name="password"
            type="password"
            autoComplete="current-password"
            required
            value={password}
            onChange={(event) => setPassword(event.target.value)}
          />
        </div>
        <button type="submit" disabled={busy}>
          {busy ? 'Signing in...' : 'Sign in'}
        </button>
        {error && (
          <div role="alert" className="alert">
            {error}
          </div>
        )}
      </form>
    </main>
  )
}

export function AppsPage({ user }: { user: User }) {
  const [apps, setApps] = useState<AppSummary[] | null>(null)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')
  const [selected, setSelected] = useState<string | null>(null)
  const [appId, setAppId] = useState('')
  const [name, setName] = useState('')

  const reload = async () => {
    setError('')
    try {
      setApps(await listApps())
    } catch (err) {
      setError(errorText(err))
    }
  }

  useEffect(() => {
    void reload()
  }, [])

  const handleCreate = async (event: FormEvent) => {
    event.preventDefault()
    setError('')
    setNotice('')
    try {
      const created = await createApp(appId.trim(), name.trim())
      setAppId('')
      setName('')
      setNotice(`Created ${created.appId}`)
      await reload()
    } catch (err) {
      setError(errorText(err))
    }
  }

  if (selected) {
    return (
      <AppDetail
        appId={selected}
        user={user}
        onBack={async () => {
          setSelected(null)
          await reload()
        }}
      />
    )
  }

  return (
    <div>
      <section className="card" aria-labelledby="apps-heading">
        <h2 id="apps-heading">Apps</h2>
        {error && (
          <div role="alert" className="alert">
            {error}
          </div>
        )}
        {notice && <div className="notice">{notice}</div>}
        {user.role === 'operator' && (
          <form className="form-grid" onSubmit={handleCreate} aria-label="Create app">
            <div className="field">
              <label htmlFor="app-id">App ID</label>
              <input
                id="app-id"
                value={appId}
                onChange={(event) => setAppId(event.target.value)}
                required
                placeholder="dev.omnilet.demo"
              />
            </div>
            <div className="field">
              <label htmlFor="app-name">App name</label>
              <input id="app-name" value={name} onChange={(event) => setName(event.target.value)} required />
            </div>
            <div>
              <button type="submit">Create app</button>
            </div>
          </form>
        )}
        {!apps && <p>Loading...</p>}
        {apps && apps.length === 0 && <p className="muted">No apps yet.</p>}
        {apps && apps.length > 0 && (
          <table>
            <thead>
              <tr>
                <th>App ID</th>
                <th>Name</th>
                <th>Stable</th>
                <th>Canary</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {apps.map((app) => (
                <tr key={app.appId}>
                  <td>{app.appId}</td>
                  <td>{app.name}</td>
                  <td>{app.stableVersion ?? 'none'}</td>
                  <td>{app.canaryVersion ? `${app.canaryVersion} (${app.canaryPercent}%)` : 'none'}</td>
                  <td>
                    <button type="button" className="link" onClick={() => setSelected(app.appId)}>
                      Open {app.appId}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
    </div>
  )
}

function AppDetail({ appId, user, onBack }: { appId: string; user: User; onBack: () => Promise<void> }) {
  const [app, setApp] = useState<AppSummary | null>(null)
  const [versions, setVersions] = useState<VersionSummary[] | null>(null)
  const [selectedVersion, setSelectedVersion] = useState<string | null>(null)
  const [name, setName] = useState('')
  const [packageVersion, setPackageVersion] = useState('')
  const [fileInput, setFileInput] = useState<HTMLInputElement | null>(null)
  const [canaryPercent, setCanaryPercent] = useState('10')
  const [canaryDevices, setCanaryDevices] = useState('')
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')
  const [busy, setBusy] = useState(false)
  const isOperator = user.role === 'operator'

  const reload = async () => {
    try {
      const [nextApp, nextVersions] = await Promise.all([getApp(appId), listVersions(appId)])
      setApp(nextApp)
      setVersions(nextVersions)
      setName((current) => current || nextApp.name)
    } catch (err) {
      setError(errorText(err))
    }
  }

  useEffect(() => {
    void reload()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [appId])

  const run = async (label: string, action: () => Promise<void>) => {
    setError('')
    setNotice('')
    setBusy(true)
    try {
      await action()
      setNotice(label)
      await reload()
    } catch (err) {
      setError(errorText(err))
    } finally {
      setBusy(false)
    }
  }

  const handleRename = async (event: FormEvent) => {
    event.preventDefault()
    await run('App name saved', async () => {
      await updateApp(appId, name.trim())
    })
  }

  const handleCreateVersion = async (event: FormEvent) => {
    event.preventDefault()
    const files = await filesToPayload(fileInput?.files ?? null)
    if (!files.length) {
      setError('Choose at least one package file')
      return
    }
    await run('Version draft created', async () => {
      const created = await createVersion(appId, packageVersion.trim(), files)
      setPackageVersion('')
      if (fileInput) fileInput.value = ''
      setSelectedVersion(created.packageVersion)
    })
  }

  const current = versions?.find((item) => item.packageVersion === selectedVersion) ?? null

  return (
    <div>
      <div className="actions">
        <button type="button" className="secondary" onClick={() => void onBack()}>
          Back to apps
        </button>
      </div>
      {error && (
        <div role="alert" className="alert">
          {error}
        </div>
      )}
      {notice && <div className="notice">{notice}</div>}
      {!app && <p>Loading...</p>}
      {app && (
        <>
          <section className="card" aria-labelledby="app-detail-heading">
            <h2 id="app-detail-heading">{app.name}</h2>
            <p className="muted">App ID: {app.appId}</p>
            <p>
              Stable: <strong>{app.stableVersion ?? 'none'}</strong> | Previous:{' '}
              <strong>{app.previousVersion ?? 'none'}</strong> | Canary:{' '}
              <strong>
                {app.canaryVersion
                  ? `${app.canaryVersion} (${app.canaryPercent}%, devices: ${
                      app.canaryDevices.length ? app.canaryDevices.join(', ') : 'none'
                    })`
                  : 'none'}
              </strong>
            </p>
            {isOperator && (
              <form className="form-grid" onSubmit={handleRename} aria-label="Rename app">
                <div className="field">
                  <label htmlFor="rename-app">App name</label>
                  <input id="rename-app" value={name} onChange={(event) => setName(event.target.value)} required />
                </div>
                <div className="actions">
                  <button type="submit" disabled={busy}>
                    Save name
                  </button>
                  <button type="button" className="secondary" disabled={busy} onClick={() => void run('Canary promoted', () => promoteCanary(appId))}>
                    Promote canary
                  </button>
                  <button type="button" className="secondary" disabled={busy} onClick={() => void run('Rolled back', () => rollbackApp(appId))}>
                    Rollback
                  </button>
                  <button
                    type="button"
                    className="danger"
                    disabled={busy}
                    onClick={() =>
                      void run('App deleted', async () => {
                        await deleteApp(appId)
                        await onBack()
                      })
                    }
                  >
                    Delete app
                  </button>
                </div>
              </form>
            )}
          </section>

          <section className="card" aria-labelledby="versions-heading">
            <h2 id="versions-heading">Versions</h2>
            {isOperator && (
              <form className="form-grid" onSubmit={handleCreateVersion} aria-label="Create version">
                <div className="field">
                  <label htmlFor="package-version">Package version</label>
                  <input
                    id="package-version"
                    value={packageVersion}
                    onChange={(event) => setPackageVersion(event.target.value)}
                    placeholder="0.1.0"
                    required
                  />
                </div>
                <div className="field">
                  <label htmlFor="package-files">Package files</label>
                  <input
                    id="package-files"
                    type="file"
                    multiple
                    ref={setFileInput}
                  />
                </div>
                <div>
                  <button type="submit" disabled={busy}>
                    Create version
                  </button>
                </div>
              </form>
            )}
            {!versions && <p>Loading...</p>}
            {versions && versions.length === 0 && <p className="muted">No versions yet.</p>}
            {versions && versions.length > 0 && (
              <table>
                <thead>
                  <tr>
                    <th>Version</th>
                    <th>State</th>
                    <th>Files</th>
                    <th />
                  </tr>
                </thead>
                <tbody>
                  {versions.map((version) => (
                    <tr key={version.packageVersion}>
                      <td>{version.packageVersion}</td>
                      <td>{version.state}</td>
                      <td>{version.files.length}</td>
                      <td>
                        <button
                          type="button"
                          className="link"
                          aria-pressed={selectedVersion === version.packageVersion}
                          onClick={() => setSelectedVersion(version.packageVersion)}
                        >
                          Version {version.packageVersion} ({version.state})
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
            {current && (
              <div className="card" style={{ marginTop: '1rem' }}>
                <h3>
                  Selected version {current.packageVersion} ({current.state})
                </h3>
                <p>Files: {current.files.map((file) => file.path).join(', ')}</p>
                {current.rejectionReason && <p>Rejection reason: {current.rejectionReason}</p>}
                {isOperator && current.state === 'draft' && (
                  <div className="actions">
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => void run('Submitted for review', () => submitVersion(appId, current.packageVersion))}
                    >
                      Submit for review
                    </button>
                  </div>
                )}
                {isOperator && current.state === 'approved' && (
                  <div className="actions">
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => void run('Published stable', () => publishVersion(appId, current.packageVersion, 'stable'))}
                    >
                      Publish stable
                    </button>
                    <div className="field">
                      <label htmlFor="canary-percent">Canary percent</label>
                      <input
                        id="canary-percent"
                        type="number"
                        min="0"
                        max="100"
                        value={canaryPercent}
                        onChange={(event) => setCanaryPercent(event.target.value)}
                      />
                    </div>
                    <div className="field">
                      <label htmlFor="canary-devices">Canary devices</label>
                      <input
                        id="canary-devices"
                        value={canaryDevices}
                        onChange={(event) => setCanaryDevices(event.target.value)}
                        placeholder="device-a, device-b"
                      />
                    </div>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() =>
                        void run('Published canary', () =>
                          publishVersion(
                            appId,
                            current.packageVersion,
                            'canary',
                            Number(canaryPercent),
                            canaryDevices
                              .split(',')
                              .map((item) => item.trim())
                              .filter(Boolean),
                          ),
                        )
                      }
                    >
                      Publish canary
                    </button>
                  </div>
                )}
                {isOperator && current.state === 'published' && (
                  <div className="actions">
                    <button
                      type="button"
                      className="danger"
                      disabled={busy}
                      onClick={() => void run('Version disabled', () => disableVersion(appId, current.packageVersion))}
                    >
                      Disable version
                    </button>
                  </div>
                )}
              </div>
            )}
          </section>
        </>
      )}
    </div>
  )
}

function ReviewItemCard({
  review,
  canReview,
  onDone,
}: {
  review: ReviewItem
  canReview: boolean
  onDone: (message: string) => Promise<void>
}) {
  const [reason, setReason] = useState('')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const label = `${review.appId} ${review.packageVersion}`

  const act = async (labelText: string, action: () => Promise<void>) => {
    setError('')
    setBusy(true)
    try {
      await action()
      await onDone(labelText)
    } catch (err) {
      setError(errorText(err))
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="card">
      <h3>
        {review.appId} {review.packageVersion}
      </h3>
      <p>
        State: <strong>{review.state}</strong>
        {review.submittedByUsername ? ` | Submitted by: ${review.submittedByUsername}` : ''}
      </p>
      {review.reason && <p>Reason: {review.reason}</p>}
      {error && (
        <div role="alert" className="alert">
          {error}
        </div>
      )}
      {canReview && review.state === 'pending' && (
        <div>
          <div className="field">
            <label htmlFor={`reason-${review.id}`}>Rejection reason for {label}</label>
            <input
              id={`reason-${review.id}`}
              value={reason}
              onChange={(event) => setReason(event.target.value)}
            />
          </div>
          <div className="actions">
            <button
              type="button"
              disabled={busy}
              onClick={() => void act('Review approved', () => approveReview(review.id))}
            >
              Approve {label}
            </button>
            <button
              type="button"
              className="danger"
              disabled={busy}
              onClick={() => void act('Review rejected', () => rejectReview(review.id, reason))}
            >
              Reject {label}
            </button>
          </div>
        </div>
      )}
    </div>
  )
}

export function ReviewPage({ user }: { user: User }) {
  const [reviews, setReviews] = useState<ReviewItem[] | null>(null)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')

  const reload = async () => {
    try {
      setReviews(await listReviews())
    } catch (err) {
      setError(errorText(err))
    }
  }

  useEffect(() => {
    void reload()
  }, [])

  return (
    <section className="card" aria-labelledby="reviews-heading">
      <h2 id="reviews-heading">Review queue</h2>
      {error && (
        <div role="alert" className="alert">
          {error}
        </div>
      )}
      {notice && <div className="notice">{notice}</div>}
      {!reviews && <p>Loading...</p>}
      {reviews && reviews.length === 0 && <p className="muted">No reviews yet.</p>}
      {reviews?.map((review) => (
        <ReviewItemCard
          key={review.id}
          review={review}
          canReview={user.role === 'reviewer'}
          onDone={async (message) => {
            setNotice(message)
            await reload()
          }}
        />
      ))}
    </section>
  )
}

export function SettingsPage() {
  const [key, setKey] = useState<KeyConfig | null>(null)
  const [keyId, setKeyId] = useState('')
  const [signerUrl, setSignerUrl] = useState('')
  const [publicKeyB64, setPublicKeyB64] = useState('')
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    let active = true
    getKeyConfig()
      .then((value) => {
        if (!active) return
        setKey(value)
        if (value) {
          setKeyId(value.keyId)
          setSignerUrl(value.signerUrl)
          setPublicKeyB64(value.publicKeyB64)
        }
      })
      .catch((err) => {
        if (active) setError(errorText(err))
      })
      .finally(() => {
        if (active) setLoading(false)
      })
    return () => {
      active = false
    }
  }, [])

  const submit = async (event: FormEvent) => {
    event.preventDefault()
    setError('')
    setNotice('')
    try {
      const saved = await saveKeyConfig({ keyId, signerUrl, publicKeyB64 })
      setKey(saved)
      setNotice('Key settings saved')
    } catch (err) {
      setError(errorText(err))
    }
  }

  return (
    <section className="card" aria-labelledby="settings-heading">
      <h2 id="settings-heading">Key settings</h2>
      {error && (
        <div role="alert" className="alert">
          {error}
        </div>
      )}
      {notice && <div className="notice">{notice}</div>}
      {loading && <p>Loading...</p>}
      {!loading && !key && <p className="muted">No key configuration yet.</p>}
      {key && (
        <p className="muted">
          Current key: {key.keyId} | Updated by {key.updatedBy} at {key.updatedAt}
        </p>
      )}
      <form className="stack" onSubmit={submit} aria-label="Key settings">
        <div className="field">
          <label htmlFor="key-id">Key ID</label>
          <input id="key-id" value={keyId} onChange={(event) => setKeyId(event.target.value)} required />
        </div>
        <div className="field">
          <label htmlFor="signer-url">Signer URL</label>
          <input
            id="signer-url"
            value={signerUrl}
            onChange={(event) => setSignerUrl(event.target.value)}
            required
          />
        </div>
        <div className="field">
          <label htmlFor="public-key">Public key (base64)</label>
          <input
            id="public-key"
            value={publicKeyB64}
            onChange={(event) => setPublicKeyB64(event.target.value)}
            required
          />
        </div>
        <div>
          <button type="submit">Save key settings</button>
        </div>
      </form>
    </section>
  )
}

export function AuditPage() {
  const [events, setEvents] = useState<AuditEvent[] | null>(null)
  const [error, setError] = useState('')

  useEffect(() => {
    listAudit()
      .then(setEvents)
      .catch((err) => setError(errorText(err)))
  }, [])

  return (
    <section className="card" aria-labelledby="audit-heading">
      <h2 id="audit-heading">Audit events</h2>
      {error && (
        <div role="alert" className="alert">
          {error}
        </div>
      )}
      {!events && <p>Loading...</p>}
      {events && events.length === 0 && <p className="muted">No audit events yet.</p>}
      {events && events.length > 0 && (
        <table>
          <thead>
            <tr>
              <th>Time</th>
              <th>Actor</th>
              <th>Action</th>
              <th>Target</th>
              <th>Outcome</th>
              <th>Detail</th>
            </tr>
          </thead>
          <tbody>
            {events.map((event) => (
              <tr key={event.id}>
                <td>{event.ts}</td>
                <td>{event.actorId}</td>
                <td>{event.action}</td>
                <td>
                  {event.targetType}:{event.targetId}
                </td>
                <td>{event.outcome}</td>
                <td>{JSON.stringify(event.detail)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  )
}
