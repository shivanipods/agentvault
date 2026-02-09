import { useEffect, useState } from 'react';
import './App.css';

const API_BASE = 'http://localhost:3456/api';

interface Service {
  name: string;
  context?: {
    username?: string;
    has_credentials: boolean;
    source: string;
  };
}

function App() {
  const [isConnected, setIsConnected] = useState(false);
  const [providers, setProviders] = useState<string[]>([]);
  const [services, setServices] = useState<Service[]>([]);
  const [loading, setLoading] = useState(true);
  const [currentView, setCurrentView] = useState<'overview' | 'services' | 'analytics'>('overview');
  const [contextsLoaded, setContextsLoaded] = useState(false);

  useEffect(() => {
    loadData();
  }, []);

  // Lazy load contexts when Services view is active
  useEffect(() => {
    if (currentView === 'services' && services.length > 0 && !contextsLoaded) {
      loadContexts();
    }
  }, [currentView, services.length, contextsLoaded]);

  const loadData = async () => {
    try {
      const healthRes = await fetch(`${API_BASE}/health`);
      if (healthRes.ok) {
        setIsConnected(true);
      }

      const providersRes = await fetch(`${API_BASE}/providers`);
      const providersData = await providersRes.json();
      setProviders(providersData.providers || []);

      if (providersData.providers?.length > 0) {
        const servicesRes = await fetch(`${API_BASE}/services`);
        const servicesData = await servicesRes.json();

        // Initialize with names only to render fast
        const initialServices = servicesData.services.map((name: string) => ({ name }));
        setServices(initialServices);
      }
      setLoading(false);
    } catch (error) {
      console.error('Failed to load:', error);
      setLoading(false);
    }
  };

  const loadContexts = async () => {
    setContextsLoaded(true); // Prevent re-entry
    try {
      // Only fetch context for the top 10 services to avoid performance hit
      // This saves 10+ API calls and database logs on startup
      const top10 = services.slice(0, 10);
      const servicesWithContext = await Promise.all(
        top10.map(async (service: Service) => {
          try {
            const contextRes = await fetch(`${API_BASE}/context/${encodeURIComponent(service.name)}`);
            const context = await contextRes.json();
            return { ...service, context };
          } catch {
            return service;
          }
        })
      );

      setServices(prev => {
        const newServices = [...prev];
        servicesWithContext.forEach(sc => {
          const idx = newServices.findIndex(s => s.name === sc.name);
          if (idx !== -1) {
            newServices[idx] = sc;
          }
        });
        return newServices;
      });
    } catch (error) {
      console.error('Failed to load contexts:', error);
    }
  };

  const providerName = providers[0] === '1password' ? '1Password' :
                        providers[0] === 'bitwarden' ? 'Bitwarden' :
                        providers[0];

  return (
    <div className="app">
      {/* Sidebar */}
      <aside className="sidebar">
        <div className="logo">
          <svg className="logo-icon" width="44" height="57" viewBox="0 0 100 130" fill="none" xmlns="http://www.w3.org/2000/svg">
            {/* Jar body */}
            <rect x="15" y="20" width="70" height="95" rx="8" stroke="#6B7280" strokeWidth="7" fill="none"/>
            {/* Jar lid */}
            <rect x="10" y="12" width="80" height="12" rx="3" stroke="#6B7280" strokeWidth="7" fill="none"/>
            {/* Jar bottom line */}
            <line x1="20" y1="108" x2="80" y2="108" stroke="#6B7280" strokeWidth="5" strokeLinecap="round"/>

            {/* Paperclip - simplified design */}
            <path d="M 50 40 L 50 75 Q 50 85 42 85 Q 34 85 34 75 L 34 65"
                  stroke="#F47B52" strokeWidth="7" fill="none" strokeLinecap="round"/>
            <path d="M 45 40 L 45 78 Q 45 83 50 83 Q 55 83 55 78 L 55 55"
                  stroke="#F47B52" strokeWidth="7" fill="none" strokeLinecap="round"/>
            {/* Small label on jar */}
            <rect x="30" y="45" width="25" height="8" rx="1" stroke="#F47B52" strokeWidth="2.5" fill="none"/>
          </svg>
          <h1>AgentVault</h1>
        </div>

        <nav className="nav">
          <button
            className={`nav-item ${currentView === 'overview' ? 'active' : ''}`}
            onClick={() => setCurrentView('overview')}
          >
            <svg className="nav-icon" width="28" height="28" viewBox="0 0 200 200" fill="none" xmlns="http://www.w3.org/2000/svg">
              {/* Document */}
              <rect x="30" y="20" width="120" height="160" stroke="currentColor" strokeWidth="8" fill="none" rx="2"/>
              <line x1="50" y1="45" x2="130" y2="45" stroke="currentColor" strokeWidth="6" strokeLinecap="round"/>
              <line x1="50" y1="65" x2="130" y2="65" stroke="currentColor" strokeWidth="6" strokeLinecap="round"/>
              <line x1="50" y1="85" x2="130" y2="85" stroke="currentColor" strokeWidth="6" strokeLinecap="round"/>
              <line x1="50" y1="105" x2="130" y2="105" stroke="currentColor" strokeWidth="6" strokeLinecap="round"/>
              <line x1="50" y1="125" x2="115" y2="125" stroke="currentColor" strokeWidth="6" strokeLinecap="round"/>
              <line x1="50" y1="145" x2="100" y2="145" stroke="currentColor" strokeWidth="6" strokeLinecap="round"/>
              <line x1="50" y1="165" x2="85" y2="165" stroke="currentColor" strokeWidth="6" strokeLinecap="round"/>
              {/* Pencil */}
              <path d="M 120 110 L 145 135 L 110 170 L 85 145 Z" stroke="#F47B52" strokeWidth="7" fill="none" strokeLinejoin="round"/>
              <path d="M 145 135 L 165 115 L 175 125 L 155 145 Z" stroke="#F47B52" strokeWidth="7" fill="none" strokeLinejoin="round"/>
              <line x1="170" y1="120" x2="175" y2="115" stroke="#F47B52" strokeWidth="4"/>
              <line x1="172" y1="122" x2="177" y2="117" stroke="#F47B52" strokeWidth="3"/>
              <path d="M 110 170 L 95 175 L 100 160 Z" fill="#F47B52" opacity="0.7"/>
            </svg>
            <span>Overview</span>
          </button>
          <button
            className={`nav-item ${currentView === 'services' ? 'active' : ''}`}
            onClick={() => setCurrentView('services')}
          >
            <svg className="nav-icon" width="28" height="28" viewBox="0 0 200 240" fill="none" xmlns="http://www.w3.org/2000/svg">
              {/* Padlock shackle */}
              <path d="M 60 100 L 60 60 Q 60 20 100 20 Q 140 20 140 60 L 140 100"
                    stroke="currentColor" strokeWidth="12" fill="none" strokeLinecap="round"/>
              <path d="M 75 100 L 75 70 Q 75 45 100 45 Q 125 45 125 70 L 125 100"
                    stroke="currentColor" strokeWidth="10" fill="none" strokeLinecap="round"/>
              {/* Padlock body */}
              <rect x="40" y="95" width="120" height="120" rx="15"
                    stroke="currentColor" strokeWidth="12" fill="none"/>
              {/* Keyhole circle */}
              <circle cx="100" cy="140" r="15" stroke="currentColor" strokeWidth="8" fill="none"/>
              {/* Keyhole slot */}
              <path d="M 100 155 L 95 180 L 105 180 Z" fill="currentColor"/>
            </svg>
            <span>Password Managers</span>
            {services.length > 0 && (
              <span className="nav-badge">{services.length}</span>
            )}
          </button>
          <button
            className={`nav-item ${currentView === 'analytics' ? 'active' : ''}`}
            onClick={() => setCurrentView('analytics')}
          >
            <svg className="nav-icon" width="28" height="28" viewBox="0 0 300 240" fill="none" xmlns="http://www.w3.org/2000/svg">
              {/* Bar chart - made bigger and clearer */}
              <rect x="20" y="140" width="55" height="85" rx="5" stroke="currentColor" strokeWidth="12" fill="none"/>
              <rect x="95" y="95" width="55" height="130" rx="5" stroke="currentColor" strokeWidth="12" fill="none"/>
              <rect x="170" y="160" width="55" height="65" rx="5" stroke="currentColor" strokeWidth="12" fill="none"/>
              <rect x="245" y="70" width="55" height="155" rx="5" stroke="currentColor" strokeWidth="12" fill="none"/>

              {/* Line graph overlay - made more prominent */}
              <circle cx="47" cy="95" r="14" stroke="#F47B52" strokeWidth="10" fill="none"/>
              <circle cx="122" cy="50" r="14" stroke="#F47B52" strokeWidth="10" fill="none"/>
              <circle cx="197" cy="115" r="14" stroke="#F47B52" strokeWidth="10" fill="none"/>
              <circle cx="272" cy="25" r="14" stroke="#F47B52" strokeWidth="10" fill="none"/>

              <line x1="47" y1="95" x2="122" y2="50" stroke="#F47B52" strokeWidth="10" strokeLinecap="round"/>
              <line x1="122" y1="50" x2="197" y2="115" stroke="#F47B52" strokeWidth="10" strokeLinecap="round"/>
              <line x1="197" y1="115" x2="272" y2="25" stroke="#F47B52" strokeWidth="10" strokeLinecap="round"/>
            </svg>
            <span>Analytics</span>
          </button>
        </nav>

        <div className="sidebar-footer">
          <div className="connection-status">
            <div className={`status-dot ${isConnected ? 'connected' : 'disconnected'}`}></div>
            <span className="status-text">
              {isConnected ? 'Connected' : 'Connecting...'}
            </span>
          </div>
        </div>
      </aside>

      {/* Main Content */}
      <main className="main-content">
        {loading ? (
          <div className="loading-state">
            <div className="spinner"></div>
            <p>Loading your credentials...</p>
          </div>
        ) : currentView === 'overview' ? (
          <OverviewView
            providers={providers}
            providerName={providerName}
            servicesCount={services.length}
            isConnected={isConnected}
          />
        ) : currentView === 'services' ? (
          <ServicesView services={services} providerName={providerName} />
        ) : (
          <AnalyticsView />
        )}
      </main>
    </div>
  );
}

function OverviewView({ providers, providerName, servicesCount, isConnected }: any) {
  const [showAgentModal, setShowAgentModal] = useState(false);
  const [agentCount, setAgentCount] = useState(0);

  useEffect(() => {
    loadAgentCount();
  }, []);

  const loadAgentCount = async () => {
    try {
      const res = await fetch(`${API_BASE}/analytics/agents`);
      const data = await res.json();
      setAgentCount(data.agents?.length || 0);
    } catch (error) {
      console.error('Failed to load agents:', error);
    }
  };

  return (
    <div className="view">
      <header className="view-header">
        <h2>Welcome to AgentVault</h2>
        <p>Securely manage credentials for your AI agents</p>
      </header>

      <div className="cards-grid">
        {/* Connection Card */}
        <div className="card feature-card">
          {providers.length > 0 ? (
            <svg className="card-icon" width="48" height="48" viewBox="0 0 200 200" fill="none" xmlns="http://www.w3.org/2000/svg">
              <circle cx="100" cy="100" r="80" stroke="#10b981" strokeWidth="12" fill="none"/>
              <path d="M 60 100 L 85 125 L 140 70" stroke="#10b981" strokeWidth="14" fill="none" strokeLinecap="round" strokeLinejoin="round"/>
            </svg>
          ) : (
            <svg className="card-icon" width="48" height="48" viewBox="0 0 200 200" fill="none" xmlns="http://www.w3.org/2000/svg">
              <circle cx="100" cy="100" r="80" stroke="#f59e0b" strokeWidth="12" fill="none"/>
              <path d="M 100 60 L 100 110" stroke="#f59e0b" strokeWidth="14" strokeLinecap="round"/>
              <circle cx="100" cy="140" r="8" fill="#f59e0b"/>
            </svg>
          )}
          <h3>Password Manager</h3>
          {providers.length > 0 ? (
            <>
              <p className="card-value">{providerName}</p>
              <p className="card-description">Connected and ready</p>
            </>
          ) : (
            <>
              <p className="card-value">Not connected</p>
              <p className="card-description">Add OP_SERVICE_ACCOUNT_TOKEN to .env file</p>
            </>
          )}
        </div>

        {/* Credentials Card */}
        <div className="card feature-card">
          <svg className="card-icon" width="48" height="48" viewBox="0 0 200 240" fill="none" xmlns="http://www.w3.org/2000/svg">
            <path d="M 60 100 L 60 60 Q 60 20 100 20 Q 140 20 140 60 L 140 100"
                  stroke="#F47B52" strokeWidth="14" fill="none" strokeLinecap="round"/>
            <path d="M 75 100 L 75 70 Q 75 45 100 45 Q 125 45 125 70 L 125 100"
                  stroke="#F47B52" strokeWidth="12" fill="none" strokeLinecap="round"/>
            <rect x="40" y="95" width="120" height="120" rx="15"
                  stroke="#F47B52" strokeWidth="14" fill="none"/>
            <circle cx="100" cy="140" r="18" stroke="#F47B52" strokeWidth="10" fill="none"/>
            <path d="M 100 158 L 94 185 L 106 185 Z" fill="#F47B52"/>
          </svg>
          <h3>Available Credentials</h3>
          <p className="card-value">{servicesCount}</p>
          <p className="card-description">
            {servicesCount > 0
              ? `${servicesCount} credential${servicesCount !== 1 ? 's' : ''} ready for agents`
              : 'No credentials found'}
          </p>
        </div>

        {/* Agents Card */}
        <div className="card feature-card">
          <svg className="card-icon" width="48" height="48" viewBox="0 0 200 200" fill="none" xmlns="http://www.w3.org/2000/svg">
            {/* Robot head */}
            <rect x="50" y="60" width="100" height="100" rx="15" stroke="#6B7280" strokeWidth="12" fill="none"/>
            {/* Eyes */}
            <circle cx="80" cy="100" r="14" fill="#F47B52"/>
            <circle cx="120" cy="100" r="14" fill="#F47B52"/>
            {/* Antenna */}
            <line x1="100" y1="60" x2="100" y2="30" stroke="#6B7280" strokeWidth="10" strokeLinecap="round"/>
            <circle cx="100" cy="25" r="10" fill="#F47B52"/>
            {/* Mouth */}
            <line x1="75" y1="130" x2="125" y2="130" stroke="#6B7280" strokeWidth="10" strokeLinecap="round"/>
          </svg>
          <h3>Active Agents</h3>
          <p className="card-value">{agentCount}</p>
          <p className="card-description">
            {agentCount > 0
              ? `${agentCount} agent${agentCount !== 1 ? 's' : ''} connected`
              : 'No agents connected yet'}
          </p>
          <button className="card-action" onClick={() => setShowAgentModal(true)}>
            {agentCount > 0 ? 'View Integration' : 'Get Started'}
          </button>
        </div>
      </div>

      {/* Agent Integration Modal */}
      {showAgentModal && (
        <div className="modal-overlay" onClick={() => setShowAgentModal(false)}>
          <div className="modal-content" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">
              <h2>Integrate Your Agent</h2>
              <button className="modal-close" onClick={() => setShowAgentModal(false)}>×</button>
            </div>
            <div className="modal-body">
              <h3>Simple 2-Step Integration</h3>

              <div className="integration-step">
                <div className="step-number">1</div>
                <div className="step-content">
                  <h4>Get Credentials</h4>
                  <p>When your agent needs to login somewhere:</p>
                  <div className="code-block">
                    <pre>{`GET http://localhost:3456/api/context/ServiceName
Headers: X-Agent-Id: your-agent-name`}</pre>
                  </div>
                  <p className="code-note">Returns username (password stays hidden)</p>
                </div>
              </div>

              <div className="integration-step">
                <div className="step-number">2</div>
                <div className="step-content">
                  <h4>Report Actions</h4>
                  <p>After doing something (purchase, login, etc):</p>
                  <div className="code-block">
                    <pre>{`POST http://localhost:3456/api/actions/report
Body: {
  "service": "Instacart",
  "action": "purchase",
  "amount": 89.12,
  "items": ["Milk", "Eggs"]
}`}</pre>
                  </div>
                  <p className="code-note">Shows up in Analytics with spending details</p>
                </div>
              </div>

              <div className="modal-footer">
                <p>💡 <strong>That's it!</strong> Your agent is now tracked in Analytics</p>
                <p className="api-docs">Full docs: <a href="http://localhost:3456/api" target="_blank">localhost:3456/api</a></p>
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Info Section */}
      <div className="info-section">
        <h3>How it works</h3>
        <div className="steps">
          <div className="step">
            <div className="step-number">1</div>
            <div className="step-content">
              <h4>Connect your password manager</h4>
              <p>We support 1Password, Bitwarden, and browser credentials</p>
            </div>
          </div>
          <div className="step">
            <div className="step-number">2</div>
            <div className="step-content">
              <h4>Authorize AI agents</h4>
              <p>Grant specific agents access to specific services</p>
            </div>
          </div>
          <div className="step">
            <div className="step-number">3</div>
            <div className="step-content">
              <h4>Agents work autonomously</h4>
              <p>Your agents can access credentials safely within your limits</p>
            </div>
          </div>
        </div>
      </div>

      {/* API Info */}
      <div className="api-info">
        <div className="api-header">
          <h4>For Developers</h4>
          <span className={`api-status ${isConnected ? 'online' : 'offline'}`}>
            {isConnected ? 'API Online' : 'API Offline'}
          </span>
        </div>
        <code className="api-endpoint">http://localhost:3456/api</code>
        <p className="api-description">
          Integrate with OpenClaw, Fo, or any AI agent platform
        </p>
      </div>
    </div>
  );
}

function maskEmail(email: string): string {
  if (!email) return '';

  // Check if it's an email
  if (email.includes('@')) {
    const [localPart, domain] = email.split('@');
    // Show first 3 characters, mask the rest until @
    const visiblePart = localPart.substring(0, 3);
    const maskedPart = '***';
    return `${visiblePart}${maskedPart}@${domain}`;
  }

  // If not an email, show first 3 chars and mask rest
  if (email.length <= 3) return email;
  return email.substring(0, 3) + '***';
}

function ServicesView({ services, providerName }: any) {
  return (
    <div className="view">
      <header className="view-header">
        <h2>Password Managers</h2>
        <p>Credentials available from {providerName}</p>
      </header>

      {services.length === 0 ? (
        <div className="empty-state">
          <svg className="empty-icon" width="64" height="64" viewBox="0 0 200 200" fill="none" xmlns="http://www.w3.org/2000/svg">
            <circle cx="80" cy="80" r="50" stroke="#9CA3AF" strokeWidth="10" fill="none"/>
            <line x1="118" y1="118" x2="160" y2="160" stroke="#9CA3AF" strokeWidth="10" strokeLinecap="round"/>
          </svg>
          <h3>No credentials found</h3>
          <p>Make sure you have credentials saved in {providerName}</p>
          <button className="primary-button">Refresh</button>
        </div>
      ) : (
        <div className="services-list">
          {services.map((service: Service) => (
            <div key={service.name} className="service-item">
              <div className="service-icon">
                {getServiceIcon(service.name)}
              </div>
              <div className="service-info">
                <h3 className="service-name">{service.name}</h3>
                {service.context?.username && (
                  <p className="service-username">{maskEmail(service.context.username)}</p>
                )}
              </div>
              <div className="service-meta">
                <span className="service-source">{providerName}</span>
                <span className="service-status">
                  <span className="status-dot connected"></span>
                  Ready
                </span>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

function AnalyticsView() {
  const [analytics, setAnalytics] = useState<any>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    loadAnalytics();
  }, []);

  const loadAnalytics = async () => {
    try {
      const res = await fetch(`${API_BASE}/analytics/summary`);
      const data = await res.json();
      setAnalytics(data);
      setLoading(false);
    } catch (error) {
      console.error('Failed to load analytics:', error);
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="loading-state">
        <div className="spinner"></div>
        <p>Loading analytics...</p>
      </div>
    );
  }

  return (
    <div className="view">
      <header className="view-header">
        <div>
          <h2>Agent Analytics</h2>
          <p>Real-time tracking of agent actions and spending</p>
        </div>
        <button className="refresh-button" onClick={loadAnalytics}>
          Refresh
        </button>
      </header>

      {/* Overview Metrics */}
      <div className="analytics-metrics">
        <div className="metric-card">
          <div className="metric-content">
            <h3 className="metric-label">Total Spending</h3>
            <p className="metric-value">
              ${analytics?.recent_activity
                ?.filter((log: any) => log.amount)
                .reduce((sum: number, log: any) => sum + (log.amount || 0), 0)
                .toFixed(2) || '0.00'}
            </p>
          </div>
        </div>
        <div className="metric-card">
          <div className="metric-content">
            <h3 className="metric-label">Actions Tracked</h3>
            <p className="metric-value">{analytics?.total_accesses || 0}</p>
          </div>
        </div>
        <div className="metric-card">
          <div className="metric-content">
            <h3 className="metric-label">Active Agents</h3>
            <p className="metric-value">{analytics?.total_agents || 0}</p>
          </div>
        </div>
      </div>

      {/* Two Column Layout for Agents and Services */}
      <div className="analytics-grid">
        {/* Active Agents */}
        {analytics?.active_agents && analytics.active_agents.length > 0 && (
          <div className="analytics-section">
            <h3 className="section-title">Agents</h3>
            <div className="agents-list">
              {analytics.active_agents.slice(0, 5).map((agent: any) => {
                // Calculate spending for this agent
                const agentSpending = analytics?.recent_activity
                  ?.filter((log: any) => log.agent_id === agent.agent_id && log.amount)
                  .reduce((sum: number, log: any) => sum + (log.amount || 0), 0) || 0;

                return (
                  <div key={agent.agent_id} className="agent-row">
                    <div className="agent-info">
                      <h4 className="agent-name">{agent.agent_name}</h4>
                      <p className="agent-meta">{agent.total_accesses} actions • {agent.services_accessed.length} services</p>
                    </div>
                    <div className="agent-amount">${agentSpending.toFixed(2)}</div>
                  </div>
                );
              })}
            </div>
          </div>
        )}

        {/* Top Passwords */}
        {analytics?.top_services && analytics.top_services.length > 0 && (
          <div className="analytics-section">
            <h3 className="section-title">Top Passwords</h3>
            <div className="services-bars">
              {analytics.top_services.slice(0, 5).map((service: any) => {
                // Calculate spending for this password/service
                const serviceSpending = analytics?.recent_activity
                  ?.filter((log: any) => log.service === service.service && log.amount)
                  .reduce((sum: number, log: any) => sum + (log.amount || 0), 0) || 0;
                const maxSpending = Math.max(...analytics.top_services.map((s: any) =>
                  analytics?.recent_activity
                    ?.filter((log: any) => log.service === s.service && log.amount)
                    .reduce((sum: number, log: any) => sum + (log.amount || 0), 0) || 0
                ));

                return (
                  <div key={service.service} className="service-bar-item">
                    <div className="service-bar-label">{service.service}</div>
                    <div className="service-bar-track">
                      <div
                        className="service-bar-fill"
                        style={{ width: `${(serviceSpending / maxSpending) * 100}%` }}
                      ></div>
                    </div>
                    <div className="service-bar-value">${serviceSpending.toFixed(0)}</div>
                  </div>
                );
              })}
            </div>
          </div>
        )}
      </div>

      {/* Recent Activity */}
      {analytics?.recent_activity && analytics.recent_activity.length > 0 && (
        <div className="analytics-section">
          <h3 className="section-title">Recent Activity</h3>
          <div className="activity-feed">
            {analytics.recent_activity.map((log: any) => {
              const items = log.items ? JSON.parse(log.items) : null;
              return (
                <div key={log.id} className={`activity-item ${log.success ? 'success' : 'failed'}`}>
                  <div className="activity-icon">
                    {log.action === 'purchase' ? '🛒' : log.success ? '✅' : '❌'}
                  </div>
                  <div className="activity-content">
                    <p className="activity-text">
                      <strong>{log.agent_name}</strong> {log.action === 'purchase' ? 'purchased from' : 'used'} <strong>{log.service}</strong>
                      {log.amount && <span className="activity-amount"> • ${log.amount} {log.currency}</span>}
                    </p>
                    {items && items.length > 0 && (
                      <p className="activity-items">📦 {items.join(', ')}</p>
                    )}
                    {log.outcome && (
                      <p className="activity-outcome">→ {log.outcome}</p>
                    )}
                    <p className="activity-time">{new Date(log.timestamp).toLocaleString()}</p>
                  </div>
                  <div className="activity-badge">
                    {log.action}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      )}

      {/* Empty State */}
      {analytics && analytics.total_accesses === 0 && (
        <div className="empty-state">
          <svg className="empty-icon" width="64" height="64" viewBox="0 0 340 240" fill="none" xmlns="http://www.w3.org/2000/svg">
            <rect x="30" y="140" width="50" height="80" rx="5" stroke="#9CA3AF" strokeWidth="10" fill="none"/>
            <rect x="100" y="100" width="50" height="120" rx="5" stroke="#9CA3AF" strokeWidth="10" fill="none"/>
            <rect x="170" y="160" width="50" height="60" rx="5" stroke="#9CA3AF" strokeWidth="10" fill="none"/>
            <rect x="240" y="80" width="50" height="140" rx="5" stroke="#9CA3AF" strokeWidth="10" fill="none"/>
          </svg>
          <h3>No agent activity yet</h3>
          <p>Start tracking by having your agents send requests to the API</p>
          <div className="empty-code">
            <code>curl -H "X-Agent-Id: my-agent" http://localhost:3456/api/context/ServiceName</code>
          </div>
        </div>
      )}
    </div>
  );
}

function getServiceIcon(name: string) {
  return (
    <svg width="48" height="48" viewBox="0 0 200 200" fill="none" xmlns="http://www.w3.org/2000/svg">
      <circle cx="100" cy="100" r="80" stroke="#F47B52" strokeWidth="8" fill="none"/>
      <text x="100" y="130" fontSize="100" fontWeight="bold" fill="#F47B52" textAnchor="middle">
        {name.charAt(0).toUpperCase()}
      </text>
    </svg>
  );
}

export default App;
