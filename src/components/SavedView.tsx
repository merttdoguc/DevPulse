import { Bookmark, ExternalLink } from 'lucide-react';
import type { ArticleRecord, EventView, UiLanguage } from '../types/models';
import { t } from '../lib/i18n';

interface SavedViewProps {
  articles: ArticleRecord[];
  events: EventView[];
  uiLanguage: UiLanguage;
  onOpenUrl: (url: string) => void;
  onRemoveArticle: (id: string) => void;
  onRemoveEvent: (id: string) => void;
}

export function SavedView({
  articles,
  events,
  uiLanguage,
  onOpenUrl,
  onRemoveArticle,
  onRemoveEvent,
}: SavedViewProps) {
  const dict = t(uiLanguage);
  const savedEvents = events.filter((e) => e.is_saved);

  if (articles.length === 0 && savedEvents.length === 0) {
    return (
      <div className="flex flex-1 items-center justify-center p-6 text-center text-xs text-ink-muted">
        {dict.emptySaved}
      </div>
    );
  }

  return (
    <div className="min-h-0 flex-1 space-y-4 overflow-y-auto p-3">
      {articles.length > 0 && (
        <section>
          <h2 className="mb-1.5 text-xs font-semibold text-ink">
            {uiLanguage === 'tr' ? `Kaydedilen Haberler (${articles.length})` : `Saved Articles (${articles.length})`}
          </h2>
          <ul className="divide-y divide-border rounded border border-border bg-surface">
            {articles.map((art) => (
              <li key={art.id} className="flex items-start justify-between gap-2 p-2.5">
                <button
                  type="button"
                  onClick={() => onOpenUrl(art.canonical_url)}
                  className="min-w-0 flex-1 text-left"
                >
                  <div className="text-[10.5px] text-ink-muted">
                    {art.source_name} · {art.language.toUpperCase()}
                  </div>
                  <div className="mt-0.5 text-xs font-semibold text-ink hover:text-accent">
                    {art.title}
                  </div>
                </button>
                <div className="flex shrink-0 items-center gap-1">
                  <button
                    type="button"
                    onClick={() => onRemoveArticle(art.id)}
                    aria-label="Remove bookmark"
                    className="rounded p-1 text-accent hover:bg-subtle"
                  >
                    <Bookmark className="h-3.5 w-3.5" fill="currentColor" />
                  </button>
                  <button
                    type="button"
                    onClick={() => onOpenUrl(art.canonical_url)}
                    aria-label={dict.openInBrowser}
                    className="rounded p-1 text-ink-muted hover:bg-subtle hover:text-ink"
                  >
                    <ExternalLink className="h-3.5 w-3.5" />
                  </button>
                </div>
              </li>
            ))}
          </ul>
        </section>
      )}

      {savedEvents.length > 0 && (
        <section>
          <h2 className="mb-1.5 text-xs font-semibold text-ink">
            {uiLanguage === 'tr' ? `Kaydedilen Etkinlikler (${savedEvents.length})` : `Saved Events (${savedEvents.length})`}
          </h2>
          <ul className="divide-y divide-border rounded border border-border bg-surface">
            {savedEvents.map((ev) => (
              <li key={ev.id} className="flex items-start justify-between gap-2 p-2.5">
                <button
                  type="button"
                  onClick={() => onOpenUrl(ev.registration_url)}
                  className="min-w-0 flex-1 text-left"
                >
                  <div className="text-[10.5px] text-ink-muted">{ev.source_name}</div>
                  <div className="mt-0.5 text-xs font-semibold text-ink hover:text-accent">
                    {ev.title}
                  </div>
                </button>
                <div className="flex shrink-0 items-center gap-1">
                  <button
                    type="button"
                    onClick={() => onRemoveEvent(ev.id)}
                    aria-label="Remove saved event"
                    className="rounded p-1 text-accent hover:bg-subtle"
                  >
                    <Bookmark className="h-3.5 w-3.5" fill="currentColor" />
                  </button>
                  <button
                    type="button"
                    onClick={() => onOpenUrl(ev.registration_url)}
                    aria-label={dict.openInBrowser}
                    className="rounded p-1 text-ink-muted hover:bg-subtle hover:text-ink"
                  >
                    <ExternalLink className="h-3.5 w-3.5" />
                  </button>
                </div>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}
