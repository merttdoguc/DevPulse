import { Bookmark, Calendar, Newspaper, Settings, Sparkles } from 'lucide-react';
import type { UiLanguage } from '../types/models';
import { t } from '../lib/i18n';

export type ActiveTab = 'for-you' | 'all' | 'events' | 'saved' | 'settings';

interface NavBarProps {
  activeTab: ActiveTab;
  uiLanguage: UiLanguage;
  onSelect: (tab: ActiveTab) => void;
}

export function NavBar({ activeTab, uiLanguage, onSelect }: NavBarProps) {
  const dict = t(uiLanguage);

  const items: { id: ActiveTab; label: string; icon: typeof Sparkles; shortcut: string }[] = [
    { id: 'for-you', label: dict.tabs.forYou, icon: Sparkles, shortcut: '1' },
    { id: 'all', label: dict.tabs.allNews, icon: Newspaper, shortcut: '2' },
    { id: 'events', label: dict.tabs.events, icon: Calendar, shortcut: '3' },
    { id: 'saved', label: dict.tabs.saved, icon: Bookmark, shortcut: '4' },
    { id: 'settings', label: dict.tabs.settings, icon: Settings, shortcut: '5' },
  ];

  return (
    <nav
      aria-label="Ana gezinme"
      className="flex shrink-0 items-center gap-0.5 border-b border-border bg-surface px-1.5 py-1"
    >
      {items.map((item) => {
        const Icon = item.icon;
        const active = activeTab === item.id;
        return (
          <button
            key={item.id}
            type="button"
            onClick={() => onSelect(item.id)}
            aria-current={active ? 'page' : undefined}
            title={`${item.label} (${item.shortcut})`}
            className={`flex min-w-0 flex-1 items-center justify-center gap-1.5 rounded px-1.5 py-1.5 text-[11px] font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent ${
              active
                ? 'bg-accent/12 text-accent'
                : 'text-ink-muted hover:bg-subtle hover:text-ink'
            }`}
          >
            <Icon className="h-3.5 w-3.5 shrink-0" />
            <span className="truncate">{item.label}</span>
          </button>
        );
      })}
    </nav>
  );
}
