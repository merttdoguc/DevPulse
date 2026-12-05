import {
  Activity,
  Maximize2,
  Minimize2,
  Minus,
  Pin,
  RefreshCw,
  WifiOff,
} from 'lucide-react';
import type { DisplayMode, SyncStatus, UiLanguage, WindowMode } from '../types/models';
import { t } from '../lib/i18n';

interface TitleBarProps {
  uiLanguage: UiLanguage;
  displayMode: DisplayMode;
  windowMode: WindowMode;
  syncStatus: SyncStatus;
  onRefresh: () => void;
  onToggleDisplayMode: () => void;
  onToggleAlwaysOnTop: () => void;
  onMinimizeToTray: () => void;
}

function formatRelativeTime(ts: number | null, lang: UiLanguage): string {
  if (!ts) return t(lang).neverUpdated;
  const diffSec = Math.max(0, Math.floor(Date.now() / 1000) - ts);
  if (diffSec < 60) return lang === 'tr' ? 'Az önce' : 'Just now';
  const mins = Math.floor(diffSec / 60);
  if (mins < 60) return lang === 'tr' ? `${mins} dk önce` : `${mins}m ago`;
  const hrs = Math.floor(mins / 60);
  if (hrs < 24) return lang === 'tr' ? `${hrs} sa önce` : `${hrs}h ago`;
  return new Date(ts * 1000).toLocaleTimeString(lang === 'tr' ? 'tr-TR' : 'en-US', {
    hour: '2-digit',
    minute: '2-digit',
  });
}

export function TitleBar({
  uiLanguage,
  displayMode,
  windowMode,
  syncStatus,
  onRefresh,
  onToggleDisplayMode,
  onToggleAlwaysOnTop,
  onMinimizeToTray,
}: TitleBarProps) {
  const dict = t(uiLanguage);
  const isPinned = windowMode === 'always_on_top';

  return (
    <header className="flex h-10 shrink-0 select-none items-center justify-between border-b border-border bg-surface px-2.5">
      <div
        data-tauri-drag-region
        className="flex min-w-0 flex-1 cursor-move items-center gap-2 pr-2"
      >
        <span
          data-tauri-drag-region
          className="flex h-6 w-6 shrink-0 items-center justify-center rounded bg-accent/12 text-accent"
          aria-hidden="true"
        >
          <Activity className="h-3.5 w-3.5" />
        </span>
        <span
          data-tauri-drag-region
          className="truncate text-xs font-semibold tracking-tight text-ink"
        >
          DevPulse
        </span>
        <span
          data-tauri-drag-region
          className="hidden items-center gap-1 truncate text-[11px] text-ink-muted tabular-nums sm:inline-flex"
          title={
            syncStatus.last_success_at
              ? new Date(syncStatus.last_success_at * 1000).toLocaleString()
              : dict.neverUpdated
          }
        >
          {syncStatus.offline ? (
            <span className="inline-flex items-center gap-1 text-amber">
              <WifiOff className="h-3 w-3" />
              <span>{uiLanguage === 'tr' ? 'Çevrimdışı' : 'Offline'}</span>
            </span>
          ) : syncStatus.is_syncing ? (
            <span className="text-accent">{dict.syncing}</span>
          ) : (
            <span>{formatRelativeTime(syncStatus.last_success_at, uiLanguage)}</span>
          )}
        </span>
      </div>

      <div className="flex items-center gap-0.5">
        <button
          type="button"
          onClick={onRefresh}
          disabled={syncStatus.is_syncing}
          aria-label={dict.refresh}
          title={`${dict.refresh} (Ctrl+R)`}
          className="flex h-7 w-7 items-center justify-center rounded text-ink-muted transition-colors hover:bg-subtle hover:text-ink focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent disabled:opacity-50"
        >
          <RefreshCw
            className={`h-3.5 w-3.5 ${syncStatus.is_syncing ? 'animate-spin text-accent' : ''}`}
          />
        </button>

        <button
          type="button"
          onClick={onToggleAlwaysOnTop}
          aria-label={uiLanguage === 'tr' ? 'Her Zaman Üstte' : 'Always on Top'}
          aria-pressed={isPinned}
          title={
            uiLanguage === 'tr'
              ? isPinned
                ? 'Her Zaman Üstte: Açık'
                : 'Her Zaman Üstte: Kapalı'
              : isPinned
              ? 'Always on Top: On'
              : 'Always on Top: Off'
          }
          className={`flex h-7 w-7 items-center justify-center rounded transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent ${
            isPinned
              ? 'bg-accent/15 text-accent'
              : 'text-ink-muted hover:bg-subtle hover:text-ink'
          }`}
        >
          <Pin className="h-3.5 w-3.5" />
        </button>

        <button
          type="button"
          onClick={onToggleDisplayMode}
          aria-label={displayMode === 'compact' ? dict.expandedMode : dict.compactMode}
          title={displayMode === 'compact' ? dict.expandedMode : dict.compactMode}
          className="flex h-7 w-7 items-center justify-center rounded text-ink-muted transition-colors hover:bg-subtle hover:text-ink focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
        >
          {displayMode === 'compact' ? (
            <Maximize2 className="h-3.5 w-3.5" />
          ) : (
            <Minimize2 className="h-3.5 w-3.5" />
          )}
        </button>

        <button
          type="button"
          onClick={onMinimizeToTray}
          aria-label={dict.minimizeTray}
          title={dict.minimizeTray}
          className="flex h-7 w-7 items-center justify-center rounded text-ink-muted transition-colors hover:bg-subtle hover:text-ink focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
        >
          <Minus className="h-3.5 w-3.5" />
        </button>
      </div>
    </header>
  );
}
