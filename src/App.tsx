import { useCallback, useEffect, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { api } from './lib/tauri';
import type {
  ArticleRecord,
  BootstrapPayload,
  DisplayMode,
  EventPlatformInfo,
  EventView,
  RankedArticle,
  SourcePreference,
  SyncStatus,
  UserPreferences,
  WindowMode,
} from './types/models';
import { TitleBar } from './components/TitleBar';
import { NavBar, type ActiveTab } from './components/NavBar';
import { OnboardingModal } from './components/OnboardingModal';
import { NewsFeed } from './components/NewsFeed';
import { EventsView } from './components/EventsView';
import { SavedView } from './components/SavedView';
import { SettingsView } from './components/SettingsView';

export default function App() {
  const [boot, setBoot] = useState<BootstrapPayload | null>(null);
  const [activeTab, setActiveTab] = useState<ActiveTab>('for-you');
  const [articles, setArticles] = useState<RankedArticle[]>([]);
  const [savedArticles, setSavedArticles] = useState<ArticleRecord[]>([]);
  const [events, setEvents] = useState<EventView[]>([]);
  const [platforms, setPlatforms] = useState<EventPlatformInfo[]>([]);
  const [syncStatus, setSyncStatus] = useState<SyncStatus>({
    is_syncing: false,
    offline: false,
    last_success_at: null,
    last_error: null,
    sources_checked: 0,
    sources_failed: 0,
  });
  const [loadingArticles, setLoadingArticles] = useState(true);
  const [showOnboarding, setShowOnboarding] = useState(false);

  const searchInputRef = useRef<HTMLInputElement | null>(null);
  const activeTabRef = useRef<ActiveTab>(activeTab);
  const bootRef = useRef<BootstrapPayload | null>(boot);

  useEffect(() => {
    activeTabRef.current = activeTab;
  }, [activeTab]);

  useEffect(() => {
    bootRef.current = boot;
  }, [boot]);

  const loadArticles = useCallback(async (mode: 'personalized' | 'all') => {
    setLoadingArticles(true);
    try {
      const list = await api.getArticles(mode);
      setArticles(list);
    } finally {
      setLoadingArticles(false);
    }
  }, []);

  const loadEvents = useCallback(async () => {
    const list = await api.getEvents();
    setEvents(list);
  }, []);

  const loadSaved = useCallback(async () => {
    const list = await api.getSavedArticles();
    setSavedArticles(list);
  }, []);

  const refreshBootstrap = useCallback(async () => {
    const b = await api.getBootstrap();
    setBoot(b);
    setSyncStatus(b.sync_status);
    setShowOnboarding(!b.preferences.onboarding_completed);
    return b;
  }, []);

  // Initial load
  useEffect(() => {
    let mounted = true;
    (async () => {
      const b = await refreshBootstrap();
      if (!mounted) return;
      const mode = b.preferences.active_feed_mode;
      setActiveTab(mode === 'all' ? 'all' : 'for-you');
      await Promise.all([
        loadArticles(mode),
        loadEvents(),
        loadSaved(),
        api.getEventPlatforms().then((p) => mounted && setPlatforms(p)),
      ]);
    })();
    return () => {
      mounted = false;
    };
  }, [refreshBootstrap, loadArticles, loadEvents, loadSaved]);

  // Apply theme class on document root
  useEffect(() => {
    const isDark = (boot?.preferences.theme ?? 'dark') === 'dark';
    document.documentElement.classList.toggle('dark', isDark);
  }, [boot?.preferences.theme]);

  // Listen to backend Tauri events once (no re-registration or listener leak on tab/state changes)
  useEffect(() => {
    let cancelled = false;
    const unlisteners: Array<() => void> = [];

    const bind = async () => {
      const register = async <T,>(event: string, cb: (payload: T) => void) => {
        const un = await listen<T>(event, (ev) => cb(ev.payload));
        if (cancelled) {
          un();
        } else {
          unlisteners.push(un);
        }
      };

      await register<SyncStatus>('sync-status', (payload) => {
        setSyncStatus(payload);
      });
      await register<void>('articles-updated', () => {
        const mode = activeTabRef.current === 'all' ? 'all' : 'personalized';
        void loadArticles(mode);
        void loadSaved();
      });
      await register<void>('events-updated', () => {
        void loadEvents();
      });
      await register<void>('tray-refresh-requested', () => {
        void api.triggerRefresh();
      });
      await register<void>('tray-toggle-mode-requested', () => {
        const currentBoot = bootRef.current;
        if (!currentBoot) return;
        const next: DisplayMode =
          currentBoot.preferences.window.display_mode === 'compact' ? 'expanded' : 'compact';
        void api.setDisplayMode(next).then((prefs) =>
          setBoot((prev) => (prev ? { ...prev, preferences: prefs } : prev))
        );
      });
    };

    void bind();
    return () => {
      cancelled = true;
      for (const u of unlisteners) u();
    };
  }, [loadArticles, loadEvents, loadSaved]);

  // Reload articles when switching between personalized & all news
  useEffect(() => {
    if (!boot) return;
    if (activeTab === 'for-you') {
      void loadArticles('personalized');
    } else if (activeTab === 'all') {
      void loadArticles('all');
    } else if (activeTab === 'saved') {
      void loadSaved();
    }
  }, [activeTab, boot, loadArticles, loadSaved]);

  // Keyboard shortcuts: Ctrl+R refresh, / search, 1-5 tabs
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const isInput =
        target?.tagName === 'INPUT' ||
        target?.tagName === 'TEXTAREA' ||
        target?.tagName === 'SELECT';

      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'r') {
        e.preventDefault();
        void api.triggerRefresh();
        return;
      }
      if (isInput) return;

      if (e.key === '/') {
        e.preventDefault();
        searchInputRef.current?.focus();
      } else if (e.key === '1') setActiveTab('for-you');
      else if (e.key === '2') setActiveTab('all');
      else if (e.key === '3') setActiveTab('events');
      else if (e.key === '4') setActiveTab('saved');
      else if (e.key === '5') setActiveTab('settings');
    };
    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, []);

  if (!boot) {
    return (
      <div className="flex h-full items-center justify-center bg-canvas text-xs text-ink-muted">
        DevPulse...
      </div>
    );
  }

  if (showOnboarding) {
    return (
      <div className="flex h-full flex-col border border-border bg-canvas">
        <TitleBar
          uiLanguage={boot.preferences.ui_language}
          displayMode={boot.preferences.window.display_mode}
          windowMode={boot.preferences.window.window_mode}
          syncStatus={syncStatus}
          onRefresh={() => void api.triggerRefresh()}
          onToggleDisplayMode={() => {
            const next: DisplayMode =
              boot.preferences.window.display_mode === 'compact' ? 'expanded' : 'compact';
            void api.setDisplayMode(next).then((prefs) =>
              setBoot((prev) => (prev ? { ...prev, preferences: prefs } : prev))
            );
          }}
          onToggleAlwaysOnTop={() => {
            const next: WindowMode =
              boot.preferences.window.window_mode === 'always_on_top'
                ? 'normal'
                : 'always_on_top';
            void api.setWindowMode(next).then((prefs) =>
              setBoot((prev) => (prev ? { ...prev, preferences: prefs } : prev))
            );
          }}
          onMinimizeToTray={() => void api.hideToTray()}
        />
        <div className="min-h-0 flex-1">
          <OnboardingModal
            categories={boot.categories}
            initialInterests={boot.interests}
            initialTechnologies={boot.followed_technologies}
            initialKeywords={boot.custom_keywords}
            initialContentLang={boot.preferences.content_language}
            initialUiLang={boot.preferences.ui_language}
            onComplete={async (payload) => {
              await api.savePersonalization(payload);
              await refreshBootstrap();
              setShowOnboarding(false);
              await loadArticles('personalized');
            }}
          />
        </div>
      </div>
    );
  }

  const handleOpenArticle = (article: RankedArticle) => {
    void api.openExternalUrl(article.canonical_url);
    if (!article.is_read) {
      void api.setArticleRead(article.id, true);
      setArticles((prev) =>
        prev.map((a) => (a.id === article.id ? { ...a, is_read: true } : a))
      );
    }
  };

  const handleToggleArticleSaved = (id: string, next: boolean) => {
    void api.setArticleSaved(id, next).then(() => void loadSaved());
    setArticles((prev) =>
      prev.map((a) => (a.id === id ? { ...a, is_saved: next } : a))
    );
  };

  const handleToggleArticleRead = (id: string, next: boolean) => {
    void api.setArticleRead(id, next);
    setArticles((prev) =>
      prev.map((a) => (a.id === id ? { ...a, is_read: next } : a))
    );
  };

  const handleSavePrefs = async (prefs: UserPreferences) => {
    const saved = await api.savePreferences(prefs);
    setBoot((prev) => (prev ? { ...prev, preferences: saved } : prev));
  };

  return (
    <div className="flex h-full flex-col border border-border bg-canvas text-ink">
      <TitleBar
        uiLanguage={boot.preferences.ui_language}
        displayMode={boot.preferences.window.display_mode}
        windowMode={boot.preferences.window.window_mode}
        syncStatus={syncStatus}
        onRefresh={() => void api.triggerRefresh()}
        onToggleDisplayMode={() => {
          const next: DisplayMode =
            boot.preferences.window.display_mode === 'compact' ? 'expanded' : 'compact';
          void api.setDisplayMode(next).then((prefs) =>
            setBoot((prev) => (prev ? { ...prev, preferences: prefs } : prev))
          );
        }}
        onToggleAlwaysOnTop={() => {
          const next: WindowMode =
            boot.preferences.window.window_mode === 'always_on_top' ? 'normal' : 'always_on_top';
          void api.setWindowMode(next).then((prefs) =>
            setBoot((prev) => (prev ? { ...prev, preferences: prefs } : prev))
          );
        }}
        onMinimizeToTray={() => void api.hideToTray()}
      />

      <NavBar
        activeTab={activeTab}
        uiLanguage={boot.preferences.ui_language}
        onSelect={(tab) => {
          setActiveTab(tab);
          if (tab === 'for-you' || tab === 'all') {
            const nextMode = tab === 'all' ? 'all' : 'personalized';
            if (boot.preferences.active_feed_mode !== nextMode) {
              void api.setActiveFeedMode(nextMode).then((prefs) =>
                setBoot((prev) => (prev ? { ...prev, preferences: prefs } : prev))
              );
            }
          }
        }}
      />

      <main className="flex min-h-0 flex-1 flex-col">
        {(activeTab === 'for-you' || activeTab === 'all') && (
          <NewsFeed
            mode={activeTab === 'for-you' ? 'personalized' : 'all'}
            articles={articles}
            categories={boot.categories}
            uiLanguage={boot.preferences.ui_language}
            syncStatus={syncStatus}
            loading={loadingArticles}
            searchInputRef={searchInputRef}
            onOpenArticle={handleOpenArticle}
            onToggleSaved={handleToggleArticleSaved}
            onToggleRead={handleToggleArticleRead}
            onRefresh={() => void api.triggerRefresh()}
            onOpenSettings={() => setActiveTab('settings')}
          />
        )}

        {activeTab === 'events' && (
          <EventsView
            events={events}
            platforms={platforms}
            categories={boot.categories}
            interests={boot.interests}
            uiLanguage={boot.preferences.ui_language}
            onOpenUrl={(url) => void api.openExternalUrl(url)}
            onToggleSaved={(id, next) => {
              void api.setEventSaved(id, next);
              setEvents((prev) =>
                prev.map((e) => (e.id === id ? { ...e, is_saved: next } : e))
              );
            }}
            onAddUserEvent={async (input) => {
              await api.addUserEvent(input);
              await loadEvents();
            }}
            onDeleteUserEvent={async (id) => {
              await api.deleteUserEvent(id);
              await loadEvents();
            }}
          />
        )}

        {activeTab === 'saved' && (
          <SavedView
            articles={savedArticles}
            events={events}
            uiLanguage={boot.preferences.ui_language}
            onOpenUrl={(url) => void api.openExternalUrl(url)}
            onRemoveArticle={(id) => handleToggleArticleSaved(id, false)}
            onRemoveEvent={(id) => {
              void api.setEventSaved(id, false);
              setEvents((prev) =>
                prev.map((e) => (e.id === id ? { ...e, is_saved: false } : e))
              );
            }}
          />
        )}

        {activeTab === 'settings' && (
          <SettingsView
            preferences={boot.preferences}
            categories={boot.categories}
            interests={boot.interests}
            hiddenCategories={boot.hidden_categories}
            followedTechnologies={boot.followed_technologies}
            customKeywords={boot.custom_keywords}
            sources={boot.sources}
            onSavePersonalization={async (payload) => {
              await api.savePersonalization(payload);
              await refreshBootstrap();
              await loadArticles(boot.preferences.active_feed_mode);
            }}
            onSavePreferences={handleSavePrefs}
            onSetDisplayMode={async (m) => {
              const prefs = await api.setDisplayMode(m);
              setBoot((prev) => (prev ? { ...prev, preferences: prefs } : prev));
            }}
            onSetWindowMode={async (m) => {
              const prefs = await api.setWindowMode(m);
              setBoot((prev) => (prev ? { ...prev, preferences: prefs } : prev));
            }}
            onUpdateSource={async (id, enabled, pref: SourcePreference) => {
              const updated = await api.updateSourcePreference(id, enabled, pref);
              setBoot((prev) => (prev ? { ...prev, sources: updated } : prev));
              await loadArticles(boot.preferences.active_feed_mode);
            }}
            onAddCustomSource={async (name, url, language, kind) => {
              const updated = await api.addCustomSource(name, url, language, kind);
              setBoot((prev) => (prev ? { ...prev, sources: updated } : prev));
            }}
            onDeleteCustomSource={async (id) => {
              const updated = await api.deleteCustomSource(id);
              setBoot((prev) => (prev ? { ...prev, sources: updated } : prev));
            }}
            onSendTestNotification={() => api.sendTestNotification()}
            onReopenOnboarding={() => setShowOnboarding(true)}
            onExitApp={() => void api.exitApp()}
          />
        )}
      </main>
    </div>
  );
}
