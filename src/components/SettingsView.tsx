import { useState } from 'react';
import { Bell, EyeOff, Plus, Power, Trash2, X } from 'lucide-react';
import type {
  CategoryMeta,
  ContentLanguage,
  DisplayMode,
  Interest,
  PriorityLevel,
  SourcePreference,
  SourceRecord,
  ThemeMode,
  UiLanguage,
  UserPreferences,
  WindowMode,
} from '../types/models';
import { POPULAR_TECHNOLOGIES } from '../types/categories';

interface SettingsViewProps {
  preferences: UserPreferences;
  categories: CategoryMeta[];
  interests: Interest[];
  hiddenCategories: string[];
  followedTechnologies: string[];
  customKeywords: string[];
  sources: SourceRecord[];
  onSavePersonalization: (payload: {
    interests: Interest[];
    hidden_categories: string[];
    followed_technologies: string[];
    custom_keywords: string[];
    content_language: ContentLanguage;
    ui_language: UiLanguage;
    onboarding_completed: boolean;
  }) => Promise<void>;
  onSavePreferences: (prefs: UserPreferences) => Promise<void>;
  onSetDisplayMode: (mode: DisplayMode) => Promise<void>;
  onSetWindowMode: (mode: WindowMode) => Promise<void>;
  onUpdateSource: (id: string, enabled: boolean, pref: SourcePreference) => Promise<void>;
  onAddCustomSource: (name: string, url: string, language: 'tr' | 'en', kind: 'news' | 'event') => Promise<void>;
  onDeleteCustomSource: (id: string) => Promise<void>;
  onSendTestNotification: () => Promise<void>;
  onReopenOnboarding: () => void;
  onExitApp: () => void;
}

type SettingsTab = 'interests' | 'sources' | 'notifications' | 'widget';

export function SettingsView({
  preferences,
  categories,
  interests,
  hiddenCategories,
  followedTechnologies,
  customKeywords,
  sources,
  onSavePersonalization,
  onSavePreferences,
  onSetDisplayMode,
  onSetWindowMode,
  onUpdateSource,
  onAddCustomSource,
  onDeleteCustomSource,
  onSendTestNotification,
  onReopenOnboarding,
  onExitApp,
}: SettingsViewProps) {
  const [subTab, setSubTab] = useState<SettingsTab>('interests');
  const [kwInput, setKwInput] = useState('');
  const [techInput, setTechInput] = useState('');

  const [rssName, setRssName] = useState('');
  const [rssUrl, setRssUrl] = useState('');
  const [rssLang, setRssLang] = useState<'tr' | 'en'>('tr');
  const [rssKind, setRssKind] = useState<'news' | 'event'>('news');
  const [rssError, setRssError] = useState<string | null>(null);
  const [addingRss, setAddingRss] = useState(false);

  const lang = preferences.ui_language;

  const interestMap = new Map(interests.map((i) => [i.category_id, i]));
  const hiddenSet = new Set(hiddenCategories);

  const updateInterests = async (
    nextInterests: Interest[],
    nextHidden: string[],
    nextTechs: string[],
    nextKws: string[],
    nextContentLang: ContentLanguage = preferences.content_language,
    nextUiLang: UiLanguage = preferences.ui_language
  ) => {
    await onSavePersonalization({
      interests: nextInterests,
      hidden_categories: nextHidden,
      followed_technologies: nextTechs,
      custom_keywords: nextKws,
      content_language: nextContentLang,
      ui_language: nextUiLang,
      onboarding_completed: preferences.onboarding_completed,
    });
  };

  const toggleInterest = (catId: string) => {
    const existing = interestMap.get(catId);
    const next = existing
      ? interests.filter((i) => i.category_id !== catId)
      : [...interests, { category_id: catId, priority: 'medium' as PriorityLevel, enabled: true }];
    void updateInterests(next, hiddenCategories, followedTechnologies, customKeywords);
  };

  const setPriority = (catId: string, priority: PriorityLevel) => {
    const next = interests.map((i) =>
      i.category_id === catId ? { ...i, priority, enabled: true } : i
    );
    void updateInterests(next, hiddenCategories, followedTechnologies, customKeywords);
  };

  const toggleHidden = (catId: string) => {
    const nextHidden = hiddenSet.has(catId)
      ? hiddenCategories.filter((c) => c !== catId)
      : [...hiddenCategories, catId];
    const nextInterests = hiddenSet.has(catId)
      ? interests
      : interests.filter((i) => i.category_id !== catId);
    void updateInterests(nextInterests, nextHidden, followedTechnologies, customKeywords);
  };

  const addTech = (val: string) => {
    const clean = val.trim();
    if (!clean || followedTechnologies.includes(clean)) return;
    setTechInput('');
    void updateInterests(
      interests,
      hiddenCategories,
      [...followedTechnologies, clean],
      customKeywords
    );
  };

  const addKeyword = () => {
    const clean = kwInput.trim();
    if (!clean || customKeywords.includes(clean)) return;
    setKwInput('');
    void updateInterests(
      interests,
      hiddenCategories,
      followedTechnologies,
      [...customKeywords, clean]
    );
  };

  const handleAddRss = async (e: React.FormEvent) => {
    e.preventDefault();
    setRssError(null);
    setAddingRss(true);
    try {
      await onAddCustomSource(rssName, rssUrl, rssLang, rssKind);
      setRssName('');
      setRssUrl('');
    } catch (err) {
      setRssError(String(err));
    } finally {
      setAddingRss(false);
    }
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      {/* Sub-navigation */}
      <div className="flex shrink-0 gap-1 border-b border-border bg-surface px-2.5 py-1.5 text-[11px]">
        {(
          [
            ['interests', lang === 'tr' ? 'İlgi Alanları' : 'Interests'],
            ['sources', lang === 'tr' ? 'Kaynaklar' : 'Sources'],
            ['notifications', lang === 'tr' ? 'Bildirimler' : 'Notifications'],
            ['widget', lang === 'tr' ? 'Widget & Sistem' : 'Widget & System'],
          ] as const
        ).map(([id, label]) => (
          <button
            key={id}
            type="button"
            onClick={() => setSubTab(id)}
            className={`rounded px-2 py-1 font-medium transition-colors ${
              subTab === id
                ? 'bg-accent/12 text-accent'
                : 'text-ink-muted hover:bg-subtle hover:text-ink'
            }`}
          >
            {label}
          </button>
        ))}
      </div>

      <div className="min-h-0 flex-1 space-y-4 overflow-y-auto p-3 text-xs">
        {subTab === 'interests' && (
          <>
            <div className="flex items-center justify-between">
              <span className="font-semibold text-ink">
                {lang === 'tr' ? 'Kategoriler & Öncelikler (29 Konu)' : 'Categories & Priorities'}
              </span>
              <button
                type="button"
                onClick={onReopenOnboarding}
                className="text-[11px] font-medium text-accent hover:underline"
              >
                {lang === 'tr' ? 'Kurulum Sihirbazını Aç' : 'Open Setup Wizard'}
              </button>
            </div>

            <div className="space-y-1">
              {categories.map((cat) => {
                const active = interestMap.get(cat.id);
                const hidden = hiddenSet.has(cat.id);
                return (
                  <div
                    key={cat.id}
                    className={`flex items-center justify-between gap-2 rounded border px-2.5 py-1.5 ${
                      hidden
                        ? 'border-border/50 bg-subtle/40 opacity-60'
                        : active
                        ? 'border-accent/40 bg-accent/5'
                        : 'border-border bg-surface'
                    }`}
                  >
                    <label className="flex min-w-0 flex-1 cursor-pointer items-center gap-2">
                      <input
                        type="checkbox"
                        checked={Boolean(active)}
                        disabled={hidden}
                        onChange={() => toggleInterest(cat.id)}
                      />
                      <span className="truncate font-medium text-ink">
                        {lang === 'tr' ? cat.name_tr : cat.name_en}
                      </span>
                    </label>

                    <div className="flex shrink-0 items-center gap-1.5">
                      {active && !hidden && (
                        <select
                          value={active.priority}
                          onChange={(e) => setPriority(cat.id, e.target.value as PriorityLevel)}
                          aria-label={`${cat.name_en} priority`}
                          className="rounded border border-border bg-canvas px-1.5 py-0.5 text-[11px] text-ink"
                        >
                          <option value="high">{lang === 'tr' ? 'Yüksek' : 'High'}</option>
                          <option value="medium">{lang === 'tr' ? 'Orta' : 'Medium'}</option>
                          <option value="low">{lang === 'tr' ? 'Düşük' : 'Low'}</option>
                        </select>
                      )}
                      <button
                        type="button"
                        onClick={() => toggleHidden(cat.id)}
                        title={
                          hidden
                            ? lang === 'tr'
                              ? 'Gizlemeyi Kaldır'
                              : 'Unhide'
                            : lang === 'tr'
                            ? 'Kategoriyi Gizle'
                            : 'Hide Category'
                        }
                        className={`rounded p-1 ${
                          hidden ? 'bg-danger/15 text-danger' : 'text-ink-muted hover:text-ink'
                        }`}
                      >
                        <EyeOff className="h-3.5 w-3.5" />
                      </button>
                    </div>
                  </div>
                );
              })}
            </div>

            {/* Technologies */}
            <section className="space-y-2 border-t border-border pt-3">
              <h3 className="font-semibold text-ink">
                {lang === 'tr' ? 'Takip Edilen Teknolojiler' : 'Followed Technologies'}
              </h3>
              <div className="flex gap-1.5">
                <input
                  value={techInput}
                  onChange={(e) => setTechInput(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') {
                      e.preventDefault();
                      addTech(techInput);
                    }
                  }}
                  placeholder="Rust, Spring Boot, WebAssembly..."
                  className="flex-1 rounded border border-border bg-surface px-2 py-1 text-xs text-ink"
                />
                <button
                  type="button"
                  onClick={() => addTech(techInput)}
                  className="rounded border border-border bg-surface px-2.5 py-1 text-xs font-medium hover:bg-subtle"
                >
                  <Plus className="h-3.5 w-3.5" />
                </button>
              </div>
              <div className="flex flex-wrap gap-1">
                {Array.from(new Set([...POPULAR_TECHNOLOGIES, ...followedTechnologies])).map(
                  (tech) => {
                    const isFollowing = followedTechnologies.includes(tech);
                    return (
                      <button
                        key={tech}
                        type="button"
                        onClick={() => {
                          const next = isFollowing
                            ? followedTechnologies.filter((t) => t !== tech)
                            : [...followedTechnologies, tech];
                          void updateInterests(interests, hiddenCategories, next, customKeywords);
                        }}
                        className={`rounded border px-2 py-0.5 text-[11px] ${
                          isFollowing
                            ? 'border-accent bg-accent/12 text-accent font-medium'
                            : 'border-border bg-surface text-ink-muted'
                        }`}
                      >
                        {tech}
                      </button>
                    );
                  }
                )}
              </div>
            </section>

            {/* Custom Keywords */}
            <section className="space-y-2 border-t border-border pt-3">
              <h3 className="font-semibold text-ink">
                {lang === 'tr' ? 'Özel Anahtar Kelimeler' : 'Custom Keywords'}
              </h3>
              <div className="flex gap-1.5">
                <input
                  value={kwInput}
                  onChange={(e) => setKwInput(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') {
                      e.preventDefault();
                      addKeyword();
                    }
                  }}
                  placeholder={lang === 'tr' ? 'Anahtar kelime ekle...' : 'Add keyword...'}
                  className="flex-1 rounded border border-border bg-surface px-2 py-1 text-xs text-ink"
                />
                <button
                  type="button"
                  onClick={addKeyword}
                  className="rounded border border-border bg-surface px-2.5 py-1 text-xs font-medium hover:bg-subtle"
                >
                  <Plus className="h-3.5 w-3.5" />
                </button>
              </div>
              <div className="flex flex-wrap gap-1.5">
                {customKeywords.map((kw) => (
                  <span
                    key={kw}
                    className="inline-flex items-center gap-1 rounded bg-subtle px-2 py-0.5 text-[11px] text-ink"
                  >
                    <span>{kw}</span>
                    <button
                      type="button"
                      onClick={() =>
                        void updateInterests(
                          interests,
                          hiddenCategories,
                          followedTechnologies,
                          customKeywords.filter((k) => k !== kw)
                        )
                      }
                      aria-label={`Remove ${kw}`}
                      className="text-ink-muted hover:text-ink"
                    >
                      <X className="h-3 w-3" />
                    </button>
                  </span>
                ))}
              </div>
            </section>
          </>
        )}

        {subTab === 'sources' && (
          <>
            <form onSubmit={handleAddRss} className="space-y-2 rounded border border-border bg-surface p-2.5">
              <div className="font-semibold text-ink">
                {lang === 'tr' ? 'Özel RSS / Atom Kaynağı Ekle' : 'Add Custom RSS / Atom Feed'}
              </div>
              {rssError && <p className="text-[11px] text-danger">{rssError}</p>}
              <div className="grid grid-cols-1 gap-1.5 sm:grid-cols-2">
                <input
                  value={rssName}
                  onChange={(e) => setRssName(e.target.value)}
                  placeholder={lang === 'tr' ? 'Kaynak adı (opsiyonel)' : 'Source name (optional)'}
                  className="rounded border border-border bg-canvas px-2 py-1 text-xs text-ink"
                />
                <input
                  required
                  value={rssUrl}
                  onChange={(e) => setRssUrl(e.target.value)}
                  placeholder="https://example.com/feed.xml"
                  className="rounded border border-border bg-canvas px-2 py-1 text-xs text-ink"
                />
                <select
                  value={rssLang}
                  onChange={(e) => setRssLang(e.target.value as 'tr' | 'en')}
                  className="rounded border border-border bg-canvas px-2 py-1 text-xs text-ink"
                >
                  <option value="tr">Türkçe (TR)</option>
                  <option value="en">English (EN)</option>
                </select>
                <select
                  value={rssKind}
                  onChange={(e) => setRssKind(e.target.value as 'news' | 'event')}
                  className="rounded border border-border bg-canvas px-2 py-1 text-xs text-ink"
                >
                  <option value="news">{lang === 'tr' ? 'Haber Akışı' : 'News Feed'}</option>
                  <option value="event">{lang === 'tr' ? 'Etkinlik Akışı' : 'Event Feed'}</option>
                </select>
              </div>
              <button
                type="submit"
                disabled={addingRss}
                className="rounded bg-accent px-3 py-1 text-xs font-semibold text-white hover:bg-accent-hover disabled:opacity-50"
              >
                {addingRss
                  ? lang === 'tr'
                    ? 'Doğrulanıyor...'
                    : 'Verifying...'
                  : lang === 'tr'
                  ? 'Doğrula ve Ekle'
                  : 'Verify & Add'}
              </button>
            </form>

            <div className="space-y-1">
              {sources.map((src) => (
                <div
                  key={src.id}
                  className="flex items-center justify-between gap-2 rounded border border-border bg-surface px-2.5 py-2"
                >
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center gap-1.5">
                      <input
                        type="checkbox"
                        checked={src.enabled}
                        onChange={() =>
                          void onUpdateSource(src.id, !src.enabled, src.preference)
                        }
                      />
                      <span className="truncate font-medium text-ink">{src.name}</span>
                      <span className="rounded bg-subtle px-1 py-0.5 text-[10px] uppercase text-ink-muted">
                        {src.language}
                      </span>
                      {src.is_custom && (
                        <span className="rounded bg-accent/12 px-1 py-0.5 text-[10px] text-accent">
                          {lang === 'tr' ? 'Özel' : 'Custom'}
                        </span>
                      )}
                    </div>
                    {src.last_error && (
                      <p className="mt-0.5 truncate text-[10.5px] text-danger">{src.last_error}</p>
                    )}
                  </div>

                  <div className="flex shrink-0 items-center gap-1">
                    <select
                      value={src.preference}
                      onChange={(e) =>
                        void onUpdateSource(
                          src.id,
                          src.enabled,
                          e.target.value as SourcePreference
                        )
                      }
                      className="rounded border border-border bg-canvas px-1.5 py-0.5 text-[11px] text-ink"
                    >
                      <option value="followed">{lang === 'tr' ? 'Takip Et' : 'Follow'}</option>
                      <option value="neutral">{lang === 'tr' ? 'Normal' : 'Neutral'}</option>
                      <option value="excluded">{lang === 'tr' ? 'Hariç Tut' : 'Exclude'}</option>
                    </select>
                    {src.is_custom && (
                      <button
                        type="button"
                        onClick={() => void onDeleteCustomSource(src.id)}
                        aria-label="Delete source"
                        className="rounded p-1 text-ink-muted hover:text-danger"
                      >
                        <Trash2 className="h-3.5 w-3.5" />
                      </button>
                    )}
                  </div>
                </div>
              ))}
            </div>
          </>
        )}

        {subTab === 'notifications' && (
          <div className="space-y-2.5">
            <div className="rounded border border-border bg-surface p-3 space-y-2.5">
              {(
                [
                  [
                    'enabled',
                    lang === 'tr' ? 'Masaüstü Bildirimlerini Etkinleştir' : 'Enable Desktop Notifications',
                  ],
                  [
                    'news_enabled',
                    lang === 'tr' ? 'İlgili Yeni Haber Bildirimleri' : 'Relevant News Notifications',
                  ],
                  [
                    'hackathons_enabled',
                    lang === 'tr' ? 'Yeni Hackathon ve Etkinlikler' : 'New Hackathons & Events',
                  ],
                  [
                    'deadline_reminders',
                    lang === 'tr'
                      ? 'Yaklaşan Son Başvuru Hatırlatıcıları (72 sa)'
                      : 'Approaching Deadline Reminders (72h)',
                  ],
                ] as const
              ).map(([key, label]) => (
                <label key={key} className="flex cursor-pointer items-center justify-between gap-2">
                  <span className="font-medium text-ink">{label}</span>
                  <input
                    type="checkbox"
                    checked={preferences.notifications[key]}
                    onChange={(e) =>
                      void onSavePreferences({
                        ...preferences,
                        notifications: {
                          ...preferences.notifications,
                          [key]: e.target.checked,
                        },
                      })
                    }
                  />
                </label>
              ))}
            </div>

            <div className="rounded border border-border bg-subtle/50 p-2.5 text-[11px] text-ink-muted">
              {lang === 'tr'
                ? 'Widget odaktayken, ilk açılış taramasında ve Windows Rahatsız Etmeyin / Tam Ekran modunda bildirimler otomatik bastırılır.'
                : 'Notifications are suppressed while viewing the widget, during initial sync, and during Windows Do Not Disturb / Fullscreen.'}
            </div>

            <button
              type="button"
              onClick={() => void onSendTestNotification()}
              className="inline-flex items-center gap-1.5 rounded border border-border bg-surface px-3 py-1.5 text-xs font-medium text-ink hover:bg-subtle"
            >
              <Bell className="h-3.5 w-3.5 text-accent" />
              <span>{lang === 'tr' ? 'Test Bildirimi Gönder' : 'Send Test Notification'}</span>
            </button>
          </div>
        )}

        {subTab === 'widget' && (
          <div className="space-y-3">
            <div className="space-y-2.5 rounded border border-border bg-surface p-3">
              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-ink">
                  {lang === 'tr' ? 'Tema' : 'Theme'}
                </span>
                <select
                  value={preferences.theme}
                  onChange={(e) =>
                    void onSavePreferences({
                      ...preferences,
                      theme: e.target.value as ThemeMode,
                    })
                  }
                  className="rounded border border-border bg-canvas px-2 py-1 text-xs text-ink"
                >
                  <option value="dark">{lang === 'tr' ? 'Koyu' : 'Dark'}</option>
                  <option value="light">{lang === 'tr' ? 'Açık' : 'Light'}</option>
                </select>
              </div>

              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-ink">
                  {lang === 'tr' ? 'Arayüz Dili' : 'UI Language'}
                </span>
                <select
                  value={preferences.ui_language}
                  onChange={(e) =>
                    void updateInterests(
                      interests,
                      hiddenCategories,
                      followedTechnologies,
                      customKeywords,
                      preferences.content_language,
                      e.target.value as UiLanguage
                    )
                  }
                  className="rounded border border-border bg-canvas px-2 py-1 text-xs text-ink"
                >
                  <option value="tr">Türkçe</option>
                  <option value="en">English</option>
                </select>
              </div>

              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-ink">
                  {lang === 'tr' ? 'Haber İçerik Dili' : 'Content Language'}
                </span>
                <select
                  value={preferences.content_language}
                  onChange={(e) =>
                    void updateInterests(
                      interests,
                      hiddenCategories,
                      followedTechnologies,
                      customKeywords,
                      e.target.value as ContentLanguage,
                      preferences.ui_language
                    )
                  }
                  className="rounded border border-border bg-canvas px-2 py-1 text-xs text-ink"
                >
                  <option value="both">{lang === 'tr' ? 'Türkçe + İngilizce' : 'Both'}</option>
                  <option value="tr">Sadece Türkçe</option>
                  <option value="en">English Only</option>
                </select>
              </div>

              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-ink">
                  {lang === 'tr' ? 'Yenileme Sıklığı (Aktif)' : 'Refresh Interval (Active)'}
                </span>
                <select
                  value={preferences.refresh_interval_min}
                  onChange={(e) =>
                    void onSavePreferences({
                      ...preferences,
                      refresh_interval_min: Number(e.target.value) as 5 | 15 | 30 | 60,
                    })
                  }
                  className="rounded border border-border bg-canvas px-2 py-1 text-xs text-ink"
                >
                  <option value={5}>5 {lang === 'tr' ? 'dakika' : 'min'}</option>
                  <option value={15}>15 {lang === 'tr' ? 'dakika' : 'min'}</option>
                  <option value={30}>30 {lang === 'tr' ? 'dakika' : 'min'}</option>
                  <option value={60}>60 {lang === 'tr' ? 'dakika' : 'min'}</option>
                </select>
              </div>

              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-ink">
                  {lang === 'tr' ? 'Görünüm Modu' : 'Display Mode'}
                </span>
                <select
                  value={preferences.window.display_mode}
                  onChange={(e) => void onSetDisplayMode(e.target.value as DisplayMode)}
                  className="rounded border border-border bg-canvas px-2 py-1 text-xs text-ink"
                >
                  <option value="compact">{lang === 'tr' ? 'Kompakt' : 'Compact'}</option>
                  <option value="expanded">{lang === 'tr' ? 'Geniş' : 'Expanded'}</option>
                </select>
              </div>

              <div className="flex items-center justify-between gap-2">
                <span className="font-medium text-ink">
                  {lang === 'tr' ? 'Pencere Davranışı' : 'Window Stacking'}
                </span>
                <select
                  value={preferences.window.window_mode}
                  onChange={(e) => void onSetWindowMode(e.target.value as WindowMode)}
                  className="rounded border border-border bg-canvas px-2 py-1 text-xs text-ink"
                >
                  <option value="normal">{lang === 'tr' ? 'Normal' : 'Normal'}</option>
                  <option value="always_on_top">
                    {lang === 'tr' ? 'Her Zaman Üstte' : 'Always on Top'}
                  </option>
                  <option value="desktop_only">
                    {lang === 'tr' ? 'Yalnızca Masaüstünde' : 'Desktop Only'}
                  </option>
                </select>
              </div>

              <label className="flex cursor-pointer items-center justify-between gap-2">
                <span className="font-medium text-ink">
                  {lang === 'tr' ? 'Windows Başlangıcında Çalıştır' : 'Launch on Windows Startup'}
                </span>
                <input
                  type="checkbox"
                  checked={preferences.autostart}
                  onChange={(e) =>
                    void onSavePreferences({
                      ...preferences,
                      autostart: e.target.checked,
                    })
                  }
                />
              </label>
            </div>

            <button
              type="button"
              onClick={onExitApp}
              className="flex w-full items-center justify-center gap-1.5 rounded border border-danger/40 bg-danger/10 px-3 py-2 text-xs font-semibold text-danger hover:bg-danger/15"
            >
              <Power className="h-3.5 w-3.5" />
              <span>
                {lang === 'tr'
                  ? 'Uygulamadan Tamamen Çık (Arka Planı Durdur)'
                  : 'Exit Application Completely'}
              </span>
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
