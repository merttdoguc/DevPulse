import { useMemo, useState } from 'react';
import {
  AlertTriangle,
  Bookmark,
  CheckCircle2,
  Circle,
  ExternalLink,
  Search,
  Sparkles,
  WifiOff,
  X,
} from 'lucide-react';
import type {
  CategoryMeta,
  ContentLanguage,
  FeedMode,
  RankedArticle,
  SyncStatus,
  UiLanguage,
} from '../types/models';
import { getCategoryLabel } from '../types/categories';
import { t } from '../lib/i18n';

interface NewsFeedProps {
  mode: FeedMode;
  articles: RankedArticle[];
  categories: CategoryMeta[];
  uiLanguage: UiLanguage;
  syncStatus: SyncStatus;
  loading: boolean;
  searchInputRef: React.RefObject<HTMLInputElement | null>;
  onOpenArticle: (article: RankedArticle) => void;
  onToggleSaved: (id: string, next: boolean) => void;
  onToggleRead: (id: string, next: boolean) => void;
  onRefresh: () => void;
  onOpenSettings?: () => void;
}

const PAGE_SIZE = 35;

function formatDateCompact(ts: number, lang: UiLanguage): string {
  const diffSec = Math.max(0, Math.floor(Date.now() / 1000) - ts);
  if (diffSec < 3600) {
    const m = Math.max(1, Math.floor(diffSec / 60));
    return lang === 'tr' ? `${m}d` : `${m}m`;
  }
  if (diffSec < 86400) {
    const h = Math.floor(diffSec / 3600);
    return lang === 'tr' ? `${h}s` : `${h}h`;
  }
  return new Date(ts * 1000).toLocaleDateString(lang === 'tr' ? 'tr-TR' : 'en-US', {
    day: 'numeric',
    month: 'short',
  });
}

export function NewsFeed({
  mode,
  articles,
  categories,
  uiLanguage,
  syncStatus,
  loading,
  searchInputRef,
  onOpenArticle,
  onToggleSaved,
  onToggleRead,
  onRefresh,
  onOpenSettings,
}: NewsFeedProps) {
  const dict = t(uiLanguage);
  const [search, setSearch] = useState('');
  const [catFilter, setCatFilter] = useState<string>('all');
  const [langFilter, setLangFilter] = useState<ContentLanguage>('both');
  const [unreadOnly, setUnreadOnly] = useState(false);
  const [visibleCount, setVisibleCount] = useState(PAGE_SIZE);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return articles.filter((a) => {
      if (unreadOnly && a.is_read) return false;
      if (langFilter !== 'both' && a.language !== langFilter) return false;
      if (catFilter !== 'all' && !a.categories.includes(catFilter)) return false;
      if (q) {
        const hay = `${a.title} ${a.source_name} ${a.summary ?? ''} ${a.tags.join(' ')}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  }, [articles, search, catFilter, langFilter, unreadOnly]);

  const visible = filtered.slice(0, visibleCount);
  const hasMore = visibleCount < filtered.length;

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      {/* Search & Filters */}
      <div className="shrink-0 space-y-1.5 border-b border-border bg-surface px-3 py-2">
        <div className="relative flex items-center">
          <Search className="pointer-events-none absolute left-2.5 h-3.5 w-3.5 text-ink-muted" />
          <input
            ref={searchInputRef}
            type="text"
            value={search}
            onChange={(e) => {
              setSearch(e.target.value);
              setVisibleCount(PAGE_SIZE);
            }}
            onKeyDown={(e) => {
              if (e.key === 'Escape') {
                setSearch('');
                (e.currentTarget as HTMLInputElement).blur();
              }
            }}
            placeholder={dict.searchPlaceholder}
            aria-label={dict.searchPlaceholder}
            className="w-full rounded border border-border bg-canvas py-1.5 pr-7 pl-8 text-xs text-ink placeholder:text-ink-muted focus:border-accent focus:outline-none"
          />
          {search && (
            <button
              type="button"
              onClick={() => setSearch('')}
              aria-label="Clear search"
              className="absolute right-2 text-ink-muted hover:text-ink"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          )}
        </div>

        <div className="flex flex-wrap items-center gap-1.5 text-[11px]">
          <select
            value={catFilter}
            onChange={(e) => {
              setCatFilter(e.target.value);
              setVisibleCount(PAGE_SIZE);
            }}
            aria-label={dict.allCategories}
            className="max-w-[165px] rounded border border-border bg-canvas px-2 py-1 text-[11px] text-ink focus:border-accent focus:outline-none"
          >
            <option value="all">{dict.allCategories}</option>
            {categories.map((c) => (
              <option key={c.id} value={c.id}>
                {uiLanguage === 'tr' ? c.name_tr : c.name_en}
              </option>
            ))}
          </select>

          <select
            value={langFilter}
            onChange={(e) => setLangFilter(e.target.value as ContentLanguage)}
            aria-label="Language filter"
            className="rounded border border-border bg-canvas px-2 py-1 text-[11px] text-ink focus:border-accent focus:outline-none"
          >
            <option value="both">{dict.allLangs}</option>
            <option value="tr">TR</option>
            <option value="en">EN</option>
          </select>

          <button
            type="button"
            onClick={() => setUnreadOnly((u) => !u)}
            aria-pressed={unreadOnly}
            className={`rounded border px-2 py-1 text-[11px] font-medium transition-colors ${
              unreadOnly
                ? 'border-accent bg-accent/12 text-accent'
                : 'border-border bg-canvas text-ink-muted hover:text-ink'
            }`}
          >
            {dict.unreadOnly}
          </button>

          <span className="ml-auto text-[11px] text-ink-muted tabular-nums">
            {filtered.length}
          </span>
        </div>
      </div>

      {/* Offline or Partial Source Error Banner */}
      {syncStatus.offline ? (
        <div className="flex shrink-0 items-center justify-between border-b border-amber/30 bg-amber/10 px-3 py-1.5 text-[11px] text-amber">
          <span className="inline-flex items-center gap-1.5">
            <WifiOff className="h-3.5 w-3.5 shrink-0" />
            <span>{dict.offline}</span>
          </span>
          <button
            type="button"
            onClick={onRefresh}
            className="font-semibold underline hover:no-underline"
          >
            {dict.refresh}
          </button>
        </div>
      ) : syncStatus.sources_failed > 0 ? (
        <div className="flex shrink-0 items-center justify-between border-b border-border bg-subtle/70 px-3 py-1 text-[11px] text-ink-muted">
          <span className="inline-flex items-center gap-1.5">
            <AlertTriangle className="h-3 w-3 shrink-0 text-amber" />
            <span>
              {uiLanguage === 'tr'
                ? `${syncStatus.sources_failed} kaynak geçici olarak yanıt vermedi`
                : `${syncStatus.sources_failed} source(s) temporarily failed`}
            </span>
          </span>
          {onOpenSettings && (
            <button
              type="button"
              onClick={onOpenSettings}
              className="font-medium text-accent hover:underline"
            >
              {uiLanguage === 'tr' ? 'Kaynaklar' : 'Sources'}
            </button>
          )}
        </div>
      ) : null}

      {/* List */}
      <div className="min-h-0 flex-1 overflow-y-auto">
        {loading && articles.length === 0 ? (
          <div className="space-y-2 p-3">
            {[1, 2, 3, 4, 5].map((n) => (
              <div
                key={n}
                className="h-20 animate-pulse rounded border border-border bg-surface p-3"
              />
            ))}
          </div>
        ) : visible.length === 0 ? (
          <div className="flex h-full flex-col items-center justify-center gap-2 p-6 text-center">
            <p className="text-xs text-ink-muted">{dict.emptyArticles}</p>
            <button
              type="button"
              onClick={onRefresh}
              className="rounded border border-border bg-surface px-3 py-1.5 text-xs font-medium text-ink hover:bg-subtle"
            >
              {dict.refresh}
            </button>
          </div>
        ) : (
          <ul className="divide-y divide-border">
            {visible.map((item) => {
              const primaryCat = item.categories[0];
              return (
                <li
                  key={item.id}
                  className={`group px-3 py-2.5 transition-colors hover:bg-subtle/60 ${
                    item.is_read ? 'opacity-70' : ''
                  }`}
                >
                  <div className="flex items-start justify-between gap-2">
                    <button
                      type="button"
                      onClick={() => onOpenArticle(item)}
                      className="min-w-0 flex-1 text-left focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent rounded"
                    >
                      <div className="flex items-center gap-1.5 text-[11px] text-ink-muted">
                        <span className="font-medium text-ink">{item.source_name}</span>
                        <span>·</span>
                        <span className="uppercase">{item.language}</span>
                        <span>·</span>
                        <time
                          dateTime={new Date(item.published_at * 1000).toISOString()}
                          title={new Date(item.published_at * 1000).toLocaleString()}
                          className="tabular-nums"
                        >
                          {formatDateCompact(item.published_at, uiLanguage)}
                        </time>
                        {primaryCat && (
                          <>
                            <span>·</span>
                            <span className="truncate rounded bg-subtle px-1.5 py-0.5 text-[10px] font-medium text-ink-muted">
                              {getCategoryLabel(primaryCat, categories, uiLanguage)}
                            </span>
                          </>
                        )}
                      </div>

                      <h3 className="mt-1 flex items-start gap-1.5 text-[13px] leading-snug font-semibold text-ink group-hover:text-accent">
                        {!item.is_read && (
                          <span
                            className="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-accent"
                            aria-hidden="true"
                          />
                        )}
                        <span className="line-clamp-2">{item.title}</span>
                      </h3>

                      {item.summary && (
                        <p className="mt-1 line-clamp-2 text-[11.5px] leading-relaxed text-ink-muted">
                          {item.summary}
                        </p>
                      )}
                    </button>

                    <div className="flex shrink-0 flex-col items-center gap-1 pt-0.5">
                      <button
                        type="button"
                        onClick={() => onToggleSaved(item.id, !item.is_saved)}
                        aria-label={item.is_saved ? dict.saved : dict.save}
                        title={item.is_saved ? dict.saved : dict.save}
                        className={`rounded p-1 transition-colors hover:bg-surface ${
                          item.is_saved ? 'text-accent' : 'text-ink-muted hover:text-ink'
                        }`}
                      >
                        <Bookmark
                          className="h-3.5 w-3.5"
                          fill={item.is_saved ? 'currentColor' : 'none'}
                        />
                      </button>

                      <button
                        type="button"
                        onClick={() => onToggleRead(item.id, !item.is_read)}
                        aria-label={item.is_read ? dict.markUnread : dict.markRead}
                        title={item.is_read ? dict.markUnread : dict.markRead}
                        className="rounded p-1 text-ink-muted transition-colors hover:bg-surface hover:text-ink"
                      >
                        {item.is_read ? (
                          <CheckCircle2 className="h-3.5 w-3.5 text-green" />
                        ) : (
                          <Circle className="h-3.5 w-3.5" />
                        )}
                      </button>

                      <button
                        type="button"
                        onClick={() => onOpenArticle(item)}
                        aria-label={dict.openInBrowser}
                        title={dict.openInBrowser}
                        className="rounded p-1 text-ink-muted transition-colors hover:bg-surface hover:text-ink"
                      >
                        <ExternalLink className="h-3.5 w-3.5" />
                      </button>
                    </div>
                  </div>

                  {(item.duplicate_sources.length > 0 ||
                    (mode === 'personalized' && item.match_reasons.length > 0)) && (
                    <div className="mt-1.5 flex flex-wrap items-center gap-1.5 text-[10px] text-ink-muted">
                      {mode === 'personalized' && item.match_reasons.length > 0 && (
                        <span className="inline-flex items-center gap-0.5 rounded bg-accent/10 px-1.5 py-0.5 font-medium text-accent">
                          <Sparkles className="h-2.5 w-2.5" />
                          <span>
                            {uiLanguage === 'tr' ? 'İlgi eşleşmesi' : 'Interest match'}
                          </span>
                        </span>
                      )}
                      {item.duplicate_sources.length > 0 && (
                        <span className="truncate">
                          {dict.alsoOn}: {item.duplicate_sources.join(', ')}
                        </span>
                      )}
                    </div>
                  )}
                </li>
              );
            })}
          </ul>
        )}

        {hasMore && (
          <div className="border-t border-border p-3 text-center">
            <button
              type="button"
              onClick={() => setVisibleCount((c) => c + PAGE_SIZE)}
              className="rounded border border-border bg-surface px-3 py-1.5 text-xs font-medium text-ink hover:bg-subtle"
            >
              {dict.loadMore} ({filtered.length - visible.length})
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
