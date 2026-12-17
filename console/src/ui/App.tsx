import { useEffect, useState } from 'react'
import { logout, me, setCsrfToken, type User } from './api'
import { AppsPage, AuditPage, LoginPage, ReviewPage, SettingsPage } from './pages'

type Tab = 'apps' | 'review' | 'settings' | 'audit'

export default function App() {
  const [user, setUser] = useState<User | null>(null)
  const [loading, setLoading] = useState(true)
  const [tab, setTab] = useState<Tab>('apps')

  useEffect(() => {
    let active = true
    me()
      .then((res) => {
        if (!active) return
        setCsrfToken(res.csrfToken)
        setUser(res.user)
      })
      .catch(() => undefined)
      .finally(() => {
        if (active) setLoading(false)
      })
    return () => {
      active = false
    }
  }, [])

  if (loading) {
    return (
      <main>
        <p>Loading...</p>
      </main>
    )
  }

  if (!user) {
    return (
      <LoginPage
        onLogin={(nextUser, token) => {
          setCsrfToken(token)
          setUser(nextUser)
          setTab('apps')
        }}
      />
    )
  }

  const tabs: Tab[] = user.role === 'admin' ? ['apps', 'review', 'settings', 'audit'] : ['apps', 'review']

  const handleLogout = async () => {
    try {
      await logout()
    } catch {
      // Session may already be gone; returning to login is still correct.
    }
    setCsrfToken('')
    setUser(null)
  }

  return (
    <div className="app-shell">
      <header className="topbar">
        <h1>OmniLet Console</h1>
        <nav aria-label="Main">
          {tabs.map((item) => (
            <button
              key={item}
              type="button"
              aria-current={tab === item ? 'page' : undefined}
              onClick={() => setTab(item)}
            >
              {item === 'apps'
                ? 'Apps'
                : item === 'review'
                  ? 'Review'
                  : item === 'settings'
                    ? 'Key settings'
                    : 'Audit'}
            </button>
          ))}
        </nav>
        <div className="session">
          <span>
            {user.username} ({user.role})
          </span>
          <button type="button" className="secondary" onClick={handleLogout}>
            Sign out
          </button>
        </div>
      </header>
      <main>
        {tab === 'apps' && <AppsPage user={user} />}
        {tab === 'review' && <ReviewPage user={user} />}
        {tab === 'settings' && <SettingsPage />}
        {tab === 'audit' && <AuditPage />}
      </main>
    </div>
  )
}
