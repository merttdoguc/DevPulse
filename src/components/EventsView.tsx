import { useMemo, useState } from 'react';
import {
  Bookmark,
  CalendarClock,
  ExternalLink,
  Globe,
  Info,
  MapPin,
  Plus,
  Search,
  Trash2,
  X,
} from 'lucide-react';
import type {
  CategoryMeta,
  EventPlatformInfo,
  EventView,
  Interest,
  UiLanguage,
} from '../types/models';
import { getCategoryLabel } from '../types/categories';
import { t } from '../lib/i18n';

interface EventsViewProps {
  events: EventView[];
  platforms: EventPlatformInfo[];
  categories: CategoryMeta[];
  interests: Interest[];
  uiLanguage: UiLanguage;
  onOpenUrl: (url: string) => void;
  onToggleSaved: (id: string, next: boolean) => void;
  onAddUserEvent: (input: {
    title: string;
    organizer: string | null;
    location: string | null;
    is_turkiye: boolean;
    format: string;
    application_deadline: number | null;
    start_date: number | null;
    registration_url: string;
    categories: string[];
    student_friendly: boolean;
  }) => Promise<void>;
  onDeleteUserEvent: (id: string) => Promise<void>;
}

function formatDate(ts: number | null, lang: UiLanguage): string {
  if (!ts) return t(lang).notSpecified;
  return new Date(ts * 1000).toLocaleDateString(lang === 'tr' ? 'tr-TR' : 'en-US', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  });
}

function deadlineBadge(ts: number | null, lang: UiLanguage): { text: string; urgent: boolean } | null {
  if (!ts) return null;
  const diffDays = Math.ceil((ts - Date.now() / 1000) / 86400);
  if (diffDays < 0) return null;
  if (diffDays <= 7) {
    return {
      text: lang === 'tr' ? `${diffDays} gün kaldı` : `${diffDays}d left`,
      urgent: true,
    };
  }
  return {
    text: lang === 'tr' ? `${diffDays} gün` : `${diffDays}d`,
    urgent: false,
  };
}

export function EventsView({
  events,
  platforms,
  categories,
  interests,
  uiLanguage,
  onOpenUrl,
  onToggleSaved,
  onAddUserEvent,
  onDeleteUserEvent,
}: EventsViewProps) {
  const dict = t(uiLanguage);
  const [search, setSearch] = useState('');
  const [region, setRegion] = useState<'all' | 'turkiye' | 'international'>('all');
  const [format, setFormat] = useState<'all' | 'online' | 'in_person'>('all');
  const [statusFilter, setStatusFilter] = useState<'all' | 'open' | 'upcoming' | 'ongoing' | 'completed'>('all');
  const [studentOnly, setStudentOnly] = useState(false);
  const [myInterestsOnly, setMyInterestsOnly] = useState(false);
  const [upcomingDeadlinesOnly, setUpcomingDeadlinesOnly] = useState(false);
  const [showPlatforms, setShowPlatforms] = useState(false);
  const [showAddForm, setShowAddForm] = useState(false);

  const [newTitle, setNewTitle] = useState('');
  const [newOrg, setNewOrg] = useState('');
  const [newLoc, setNewLoc] = useState('');
  const [newUrl, setNewUrl] = useState('');
  const [newIsTr, setNewIsTr] = useState(true);
  const [newFormat, setNewFormat] = useState<'online' | 'in_person' | 'hybrid'>('online');
  const [newDeadline, setNewDeadline] = useState('');
  const [formErr, setFormErr] = useState<string | null>(null);

  const activeInterestIds = useMemo(
    () => new Set(interests.filter((i) => i.enabled).map((i) => i.category_id)),
    [interests]
  );

  const filtered = useMemo(() => {
    const nowSec = Math.floor(Date.now() / 1000);
    const q = search.trim().toLowerCase();
    return events.filter((ev) => {
      if (q) {
        const hay = `${ev.title} ${ev.organizer ?? ''} ${ev.location ?? ''} ${ev.source_name}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      if (region === 'turkiye' && !ev.is_turkiye) return false;
      if (region === 'international' && ev.is_turkiye) return false;
      if (format === 'online' && ev.format !== 'online' && ev.format !== 'hybrid') return false;
      if (format === 'in_person' && ev.format !== 'in_person' && ev.format !== 'hybrid') return false;
      if (statusFilter === 'open' && !ev.accepting_applications) return false;
      if (statusFilter !== 'all' && statusFilter !== 'open' && ev.status !== statusFilter) return false;
      if (studentOnly && !ev.student_friendly) return false;
      if (myInterestsOnly && !ev.categories.some((c) => activeInterestIds.has(c))) return false;
      if (upcomingDeadlinesOnly) {
        if (!ev.application_deadline) return false;
        const diff = ev.application_deadline - nowSec;
        if (diff < 0 || diff > 30 * 86400) return false;
      }
      return true;
    });
  }, [events, search, region, format, statusFilter, studentOnly, myInterestsOnly, upcomingDeadlinesOnly, activeInterestIds]);

  const submitUserEvent = async (e: React.FormEvent) => {
    e.preventDefault();
    setFormErr(null);
    try {
      const dl = newDeadline ? Math.floor(new Date(newDeadline).getTime() / 1000) : null;
      await onAddUserEvent({
        title: newTitle,
        organizer: newOrg.trim() || null,
        location: newLoc.trim() || null,
        is_turkiye: newIsTr,
        format: newFormat,
        application_deadline: dl,
        start_date: null,
        registration_url: newUrl,
        categories: ['hackathons'],
        student_friendly: true,
      });
      setNewTitle('');
      setNewOrg('');
      setNewLoc('');
      setNewUrl('');
      setNewDeadline('');
      setShowAddForm(false);
    } catch (err) {
      setFormErr(String(err));
    }
  };

  const statusBadge = (ev: EventView) => {
    if (ev.status === 'completed') {
      return {
        label: uiLanguage === 'tr' ? 'Tamamlandı' : 'Completed',
        cls: 'bg-subtle text-ink-muted',
      };
    }
    if (ev.status === 'ongoing') {
      return {
        label: uiLanguage === 'tr' ? 'Devam Ediyor' : 'Ongoing',
        cls: 'bg-green/15 text-green',
      };
    }
    if (ev.accepting_applications) {
      return {
        label: uiLanguage === 'tr' ? 'Başvuruya Açık' : 'Open',
        cls: 'bg-accent/15 text-accent',
      };
    }
    return {
      label: uiLanguage === 'tr' ? 'Yaklaşan' : 'Upcoming',
      cls: 'bg-subtle text-ink',
    };
  };

  const formatLabel = (fmt: string) => {
    if (fmt === 'online') return 'Online';
    if (fmt === 'in_person') return uiLanguage === 'tr' ? 'Yüz Yüze' : 'In-Person';
    if (fmt === 'hybrid') return uiLanguage === 'tr' ? 'Hibrit' : 'Hybrid';
    return dict.notSpecified;
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      {/* Filter Bar */}
      <div className="shrink-0 space-y-1.5 border-b border-border bg-surface px-3 py-2">
        <div className="relative flex items-center">
          <Search className="pointer-events-none absolute left-2.5 h-3.5 w-3.5 text-ink-muted" />
          <input
            type="text"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Escape') {
                setSearch('');
                (e.currentTarget as HTMLInputElement).blur();
              }
            }}
            placeholder={
              uiLanguage === 'tr'
                ? 'Hackathon, şehir veya düzenleyen ara...'
                : 'Search hackathon, city, or organizer...'
            }
            className="w-full rounded border border-border bg-canvas py-1 pr-7 pl-8 text-xs text-ink placeholder:text-ink-muted focus:border-accent focus:outline-none"
          />
          {search && (
            <button
              type="button"
              onClick={() => setSearch('')}
              aria-label="Clear event search"
              className="absolute right-2 text-ink-muted hover:text-ink"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          )}
        </div>
        <div className="flex flex-wrap items-center gap-1.5 text-[11px]">
          <select
            value={region}
            onChange={(e) => setRegion(e.target.value as typeof region)}
            aria-label="Region"
            className="rounded border border-border bg-canvas px-2 py-1 text-[11px] text-ink"
          >
            <option value="all">{uiLanguage === 'tr' ? 'Tüm Bölgeler' : 'All Regions'}</option>
            <option value="turkiye">Türkiye</option>
            <option value="international">{uiLanguage === 'tr' ? 'Uluslararası' : 'International'}</option>
          </select>

          <select
            value={format}
            onChange={(e) => setFormat(e.target.value as typeof format)}
            aria-label="Format"
            className="rounded border border-border bg-canvas px-2 py-1 text-[11px] text-ink"
          >
            <option value="all">{uiLanguage === 'tr' ? 'Tüm Formatlar' : 'All Formats'}</option>
            <option value="online">Online</option>
            <option value="in_person">{uiLanguage === 'tr' ? 'Yüz Yüze' : 'In-Person'}</option>
          </select>

          <select
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value as typeof statusFilter)}
            aria-label="Status"
            className="rounded border border-border bg-canvas px-2 py-1 text-[11px] text-ink"
          >
            <option value="all">{uiLanguage === 'tr' ? 'Tüm Durumlar' : 'All Statuses'}</option>
            <option value="open">{uiLanguage === 'tr' ? 'Başvuruya Açık' : 'Accepting Applications'}</option>
            <option value="upcoming">{uiLanguage === 'tr' ? 'Yaklaşan' : 'Upcoming'}</option>
            <option value="ongoing">{uiLanguage === 'tr' ? 'Devam Ediyor' : 'Ongoing'}</option>
            <option value="completed">{uiLanguage === 'tr' ? 'Tamamlanan' : 'Completed'}</option>
          </select>

          <div className="ml-auto flex items-center gap-1">
            <button
              type="button"
              onClick={() => setShowAddForm((v) => !v)}
              title={uiLanguage === 'tr' ? 'Etkinlik Ekle' : 'Add Event'}
              className="inline-flex items-center gap-1 rounded border border-border bg-canvas px-2 py-1 text-[11px] font-medium text-ink hover:bg-subtle"
            >
              <Plus className="h-3 w-3" />
              <span>{uiLanguage === 'tr' ? 'Ekle' : 'Add'}</span>
            </button>
            <button
              type="button"
              onClick={() => setShowPlatforms((v) => !v)}
              title={uiLanguage === 'tr' ? 'Platformlar & Kaynaklar' : 'Platforms & Sources'}
              className={`inline-flex items-center gap-1 rounded border px-2 py-1 text-[11px] font-medium ${
                showPlatforms
                  ? 'border-accent bg-accent/12 text-accent'
                  : 'border-border bg-canvas text-ink-muted hover:text-ink'
              }`}
            >
              <Info className="h-3 w-3" />
              <span>{uiLanguage === 'tr' ? 'Portallar' : 'Portals'}</span>
            </button>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-1 text-[11px]">
          <button
            type="button"
            onClick={() => setStudentOnly((v) => !v)}
            className={`rounded border px-2 py-0.5 ${
              studentOnly
                ? 'border-accent bg-accent/12 text-accent font-medium'
                : 'border-border bg-canvas text-ink-muted'
            }`}
          >
            {uiLanguage === 'tr' ? 'Öğrenci Dostu' : 'Student-Friendly'}
          </button>
          <button
            type="button"
            onClick={() => setMyInterestsOnly((v) => !v)}
            className={`rounded border px-2 py-0.5 ${
              myInterestsOnly
                ? 'border-accent bg-accent/12 text-accent font-medium'
                : 'border-border bg-canvas text-ink-muted'
            }`}
          >
            {uiLanguage === 'tr' ? 'İlgi Alanlarım' : 'My Interests'}
          </button>
          <button
            type="button"
            onClick={() => setUpcomingDeadlinesOnly((v) => !v)}
            className={`rounded border px-2 py-0.5 ${
              upcomingDeadlinesOnly
                ? 'border-amber bg-amber/12 text-amber font-medium'
                : 'border-border bg-canvas text-ink-muted'
            }`}
          >
            {uiLanguage === 'tr' ? 'Yaklaşan Son Tarih (30g)' : 'Deadlines (30d)'}
          </button>
          <span className="ml-auto text-[11px] text-ink-muted tabular-nums">
            {filtered.length}
          </span>
        </div>
      </div>

      {/* Add User Event Drawer */}
      {showAddForm && (
        <form
          onSubmit={submitUserEvent}
          className="shrink-0 space-y-2 border-b border-border bg-subtle/60 p-3 text-xs"
        >
          <div className="flex items-center justify-between">
            <span className="font-semibold text-ink">
              {uiLanguage === 'tr' ? 'Kişisel Hackathon / Etkinlik Ekle' : 'Track Custom Event'}
            </span>
            <button type="button" onClick={() => setShowAddForm(false)} className="text-ink-muted hover:text-ink">
              <X className="h-3.5 w-3.5" />
            </button>
          </div>
          {formErr && <p className="text-[11px] text-danger">{formErr}</p>}
          <div className="grid grid-cols-1 gap-1.5 sm:grid-cols-2">
            <input
              required
              value={newTitle}
              onChange={(e) => setNewTitle(e.target.value)}
              placeholder={uiLanguage === 'tr' ? 'Etkinlik adı *' : 'Event title *'}
              className="rounded border border-border bg-surface px-2 py-1 text-xs text-ink"
            />
            <input
              required
              value={newUrl}
              onChange={(e) => setNewUrl(e.target.value)}
              placeholder="https://..."
              className="rounded border border-border bg-surface px-2 py-1 text-xs text-ink"
            />
            <input
              value={newOrg}
              onChange={(e) => setNewOrg(e.target.value)}
              placeholder={uiLanguage === 'tr' ? 'Düzenleyen (opsiyonel)' : 'Organizer (optional)'}
              className="rounded border border-border bg-surface px-2 py-1 text-xs text-ink"
            />
            <input
              value={newLoc}
              onChange={(e) => setNewLoc(e.target.value)}
              placeholder={uiLanguage === 'tr' ? 'Konum (opsiyonel)' : 'Location (optional)'}
              className="rounded border border-border bg-surface px-2 py-1 text-xs text-ink"
            />
            <div className="flex items-center gap-2">
              <select
                value={newFormat}
                onChange={(e) => setNewFormat(e.target.value as typeof newFormat)}
                className="rounded border border-border bg-surface px-2 py-1 text-xs text-ink"
              >
                <option value="online">Online</option>
                <option value="in_person">{uiLanguage === 'tr' ? 'Yüz Yüze' : 'In-Person'}</option>
                <option value="hybrid">{uiLanguage === 'tr' ? 'Hibrit' : 'Hybrid'}</option>
              </select>
              <label className="inline-flex items-center gap-1 text-[11px] text-ink">
                <input
                  type="checkbox"
                  checked={newIsTr}
                  onChange={(e) => setNewIsTr(e.target.checked)}
                />
                <span>Türkiye</span>
              </label>
            </div>
            <input
              type="date"
              value={newDeadline}
              onChange={(e) => setNewDeadline(e.target.value)}
              aria-label="Application deadline"
              className="rounded border border-border bg-surface px-2 py-1 text-xs text-ink"
            />
          </div>
          <div className="flex justify-end">
            <button
              type="submit"
              className="rounded bg-accent px-3 py-1 text-xs font-semibold text-white hover:bg-accent-hover"
            >
              {dict.save}
            </button>
          </div>
        </form>
      )}

      {/* Platform Directory & Limitations */}
      {showPlatforms && (
        <div className="shrink-0 max-h-56 overflow-y-auto border-b border-border bg-subtle/50 p-3 text-[11px]">
          <p className="mb-2 font-semibold text-ink">
            {uiLanguage === 'tr'
              ? 'Hackathon & Etkinlik Platformları (Şeffaf Entegrasyon Durumu)'
              : 'Hackathon & Event Platforms (Integration Status)'}
          </p>
          <div className="space-y-1.5">
            {platforms.map((p) => (
              <div
                key={p.id}
                className="flex items-start justify-between gap-2 rounded border border-border bg-surface p-2"
              >
                <div className="min-w-0">
                  <div className="flex items-center gap-1.5">
                    <span className="font-semibold text-ink">{p.name}</span>
                    <span
                      className={`rounded px-1.5 py-0.5 text-[10px] font-medium ${
                        p.integration_status === 'api_active'
                          ? 'bg-green/15 text-green'
                          : 'bg-amber/15 text-amber'
                      }`}
                    >
                      {p.integration_status === 'api_active'
                        ? uiLanguage === 'tr'
                          ? 'Otomatik API'
                          : 'Auto API'
                        : uiLanguage === 'tr'
                        ? 'Resmi Portal'
                        : 'Manual Portal'}
                    </span>
                  </div>
                  <p className="mt-0.5 text-ink-muted">
                    {uiLanguage === 'tr' ? p.note_tr : p.note_en}
                  </p>
                </div>
                <button
                  type="button"
                  onClick={() => onOpenUrl(p.portal_url)}
                  className="shrink-0 rounded border border-border px-2 py-1 text-[10px] font-medium text-accent hover:bg-subtle"
                >
                  {uiLanguage === 'tr' ? 'Aç' : 'Open'}
                </button>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Event Cards */}
      <div className="min-h-0 flex-1 overflow-y-auto">
        {filtered.length === 0 ? (
          <div className="flex h-full items-center justify-center p-6 text-center text-xs text-ink-muted">
            {uiLanguage === 'tr'
              ? 'Seçili filtrelere uyan hackathon veya etkinlik bulunamadı.'
              : 'No hackathons or events match the selected filters.'}
          </div>
        ) : (
          <ul className="divide-y divide-border">
            {filtered.map((ev) => {
              const st = statusBadge(ev);
              const dlBadge = deadlineBadge(ev.application_deadline, uiLanguage);
              return (
                <li key={ev.id} className="space-y-1.5 px-3 py-2.5 hover:bg-subtle/50">
                  <div className="flex items-start justify-between gap-2">
                    <div className="min-w-0 flex-1">
                      <div className="flex flex-wrap items-center gap-1.5 text-[10.5px]">
                        <span className={`rounded px-1.5 py-0.5 font-semibold ${st.cls}`}>
                          {st.label}
                        </span>
                        <span className="rounded bg-subtle px-1.5 py-0.5 font-medium text-ink-muted">
                          {formatLabel(ev.format)}
                        </span>
                        {ev.is_turkiye && (
                          <span className="rounded bg-accent/12 px-1.5 py-0.5 font-medium text-accent">
                            Türkiye
                          </span>
                        )}
                        {dlBadge && (
                          <span
                            className={`inline-flex items-center gap-1 rounded px-1.5 py-0.5 font-semibold tabular-nums ${
                              dlBadge.urgent ? 'bg-amber/15 text-amber' : 'bg-subtle text-ink-muted'
                            }`}
                          >
                            <CalendarClock className="h-3 w-3" />
                            <span>{dlBadge.text}</span>
                          </span>
                        )}
                      </div>

                      <h3 className="mt-1 text-[13px] leading-snug font-semibold text-ink">
                        {ev.title}
                      </h3>
                    </div>

                    <div className="flex shrink-0 items-center gap-1">
                      <button
                        type="button"
                        onClick={() => onToggleSaved(ev.id, !ev.is_saved)}
                        aria-label={ev.is_saved ? dict.saved : dict.save}
                        className={`rounded p-1 hover:bg-surface ${
                          ev.is_saved ? 'text-accent' : 'text-ink-muted hover:text-ink'
                        }`}
                      >
                        <Bookmark className="h-3.5 w-3.5" fill={ev.is_saved ? 'currentColor' : 'none'} />
                      </button>
                      {ev.is_user_added && (
                        <button
                          type="button"
                          onClick={() => onDeleteUserEvent(ev.id)}
                          aria-label="Delete"
                          className="rounded p-1 text-ink-muted hover:bg-surface hover:text-danger"
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      )}
                    </div>
                  </div>

                  <div className="grid grid-cols-2 gap-x-3 gap-y-1 text-[11px] text-ink-muted">
                    <div className="truncate">
                      <span className="font-medium text-ink">
                        {uiLanguage === 'tr' ? 'Düzenleyen: ' : 'Organizer: '}
                      </span>
                      {ev.organizer ?? dict.notSpecified}
                    </div>
                    <div className="inline-flex items-center gap-1 truncate">
                      {ev.format === 'online' ? (
                        <Globe className="h-3 w-3 shrink-0" />
                      ) : (
                        <MapPin className="h-3 w-3 shrink-0" />
                      )}
                      <span className="truncate">
                        {ev.location ?? ev.country ?? dict.notSpecified}
                      </span>
                    </div>
                    <div className="tabular-nums">
                      <span className="font-medium text-ink">
                        {uiLanguage === 'tr' ? 'Son Başvuru: ' : 'Deadline: '}
                      </span>
                      {formatDate(ev.application_deadline, uiLanguage)}
                    </div>
                    <div className="tabular-nums">
                      <span className="font-medium text-ink">
                        {uiLanguage === 'tr' ? 'Tarih: ' : 'Dates: '}
                      </span>
                      {ev.start_date
                        ? `${formatDate(ev.start_date, uiLanguage)}${
                            ev.end_date ? ` – ${formatDate(ev.end_date, uiLanguage)}` : ''
                          }`
                        : dict.notSpecified}
                    </div>
                  </div>

                  {ev.requirements && (
                    <p className="text-[11px] text-ink-muted">
                      <span className="font-medium text-ink">
                        {uiLanguage === 'tr' ? 'Katılım Koşulu: ' : 'Requirements: '}
                      </span>
                      {ev.requirements}
                    </p>
                  )}

                  <div className="flex items-center justify-between gap-2 pt-0.5">
                    <div className="flex flex-wrap gap-1">
                      {ev.categories.slice(0, 3).map((cid) => (
                        <span
                          key={cid}
                          className="rounded bg-subtle px-1.5 py-0.5 text-[10px] text-ink-muted"
                        >
                          {getCategoryLabel(cid, categories, uiLanguage)}
                        </span>
                      ))}
                      <span className="rounded bg-subtle px-1.5 py-0.5 text-[10px] text-ink-muted">
                        {ev.source_name}
                      </span>
                    </div>

                    <button
                      type="button"
                      onClick={() => onOpenUrl(ev.registration_url)}
                      className="inline-flex shrink-0 items-center gap-1 rounded bg-accent px-2.5 py-1 text-[11px] font-semibold text-white hover:bg-accent-hover"
                    >
                      <span>{dict.applyNow}</span>
                      <ExternalLink className="h-3 w-3" />
                    </button>
                  </div>
                </li>
              );
            })}
          </ul>
        )}
      </div>
    </div>
  );
}
