import { useState } from 'react';
import { Check, Plus, X } from 'lucide-react';
import type {
  CategoryMeta,
  ContentLanguage,
  Interest,
  PriorityLevel,
  UiLanguage,
} from '../types/models';
import { POPULAR_TECHNOLOGIES } from '../types/categories';
import { t } from '../lib/i18n';

interface OnboardingModalProps {
  categories: CategoryMeta[];
  initialInterests: Interest[];
  initialTechnologies: string[];
  initialKeywords: string[];
  initialContentLang: ContentLanguage;
  initialUiLang: UiLanguage;
  onComplete: (payload: {
    interests: Interest[];
    hidden_categories: string[];
    followed_technologies: string[];
    custom_keywords: string[];
    content_language: ContentLanguage;
    ui_language: UiLanguage;
    onboarding_completed: boolean;
  }) => Promise<void>;
}

export function OnboardingModal({
  categories,
  initialInterests,
  initialTechnologies,
  initialKeywords,
  initialContentLang,
  initialUiLang,
  onComplete,
}: OnboardingModalProps) {
  const [uiLang, setUiLang] = useState<UiLanguage>(initialUiLang);
  const [contentLang, setContentLang] = useState<ContentLanguage>(initialContentLang);
  const [selected, setSelected] = useState<Record<string, PriorityLevel>>(() => {
    if (initialInterests.length > 0) {
      const map: Record<string, PriorityLevel> = {};
      for (const i of initialInterests) {
        if (i.enabled) map[i.category_id] = i.priority;
      }
      return map;
    }
    return {
      ai: 'high',
      'software-engineering': 'high',
      backend: 'medium',
      hackathons: 'high',
    };
  });
  const [techs, setTechs] = useState<string[]>(initialTechnologies);
  const [keywords, setKeywords] = useState<string[]>(initialKeywords);
  const [kwInput, setKwInput] = useState('');
  const [saving, setSaving] = useState(false);

  const dict = t(uiLang);

  const toggleCat = (id: string) => {
    setSelected((prev) => {
      const copy = { ...prev };
      if (copy[id]) {
        delete copy[id];
      } else {
        copy[id] = 'medium';
      }
      return copy;
    });
  };

  const cyclePriority = (id: string) => {
    setSelected((prev) => {
      const cur = prev[id];
      if (!cur) return prev;
      const next: PriorityLevel = cur === 'high' ? 'medium' : cur === 'medium' ? 'low' : 'high';
      return { ...prev, [id]: next };
    });
  };

  const toggleTech = (tech: string) => {
    setTechs((prev) =>
      prev.includes(tech) ? prev.filter((item) => item !== tech) : [...prev, tech]
    );
  };

  const addKeyword = () => {
    const v = kwInput.trim();
    if (!v || keywords.includes(v)) return;
    setKeywords((prev) => [...prev, v]);
    setKwInput('');
  };

  const handleSave = async () => {
    setSaving(true);
    try {
      const interests: Interest[] = Object.entries(selected).map(([category_id, priority]) => ({
        category_id,
        priority,
        enabled: true,
      }));
      await onComplete({
        interests,
        hidden_categories: [],
        followed_technologies: techs,
        custom_keywords: keywords,
        content_language: contentLang,
        ui_language: uiLang,
        onboarding_completed: true,
      });
    } finally {
      setSaving(false);
    }
  };

  const priorityLabel = (p: PriorityLevel) => {
    if (uiLang === 'tr') {
      return p === 'high' ? 'Yüksek' : p === 'medium' ? 'Orta' : 'Düşük';
    }
    return p === 'high' ? 'High' : p === 'medium' ? 'Med' : 'Low';
  };

  return (
    <div className="flex h-full flex-col bg-canvas text-ink">
      <div className="border-b border-border bg-surface px-4 py-3">
        <div className="flex items-center justify-between gap-2">
          <div>
            <h1 className="text-sm font-semibold text-ink">{dict.onboardingTitle}</h1>
            <p className="mt-0.5 text-xs text-ink-muted">{dict.onboardingSubtitle}</p>
          </div>
          <div className="flex items-center gap-1 rounded border border-border bg-subtle p-0.5 text-[11px]">
            <button
              type="button"
              onClick={() => setUiLang('tr')}
              className={`rounded px-2 py-0.5 font-medium ${
                uiLang === 'tr' ? 'bg-surface text-ink shadow-xs' : 'text-ink-muted'
              }`}
            >
              TR
            </button>
            <button
              type="button"
              onClick={() => setUiLang('en')}
              className={`rounded px-2 py-0.5 font-medium ${
                uiLang === 'en' ? 'bg-surface text-ink shadow-xs' : 'text-ink-muted'
              }`}
            >
              EN
            </button>
          </div>
        </div>
      </div>

      <div className="flex-1 space-y-4 overflow-y-auto p-4">
        {/* Content Language */}
        <section>
          <h2 className="mb-1.5 text-xs font-semibold text-ink">
            {uiLang === 'tr' ? 'Haber Dili Tercihi' : 'Content Language'}
          </h2>
          <div className="grid grid-cols-3 gap-1.5">
            {(['both', 'tr', 'en'] as const).map((lang) => (
              <button
                key={lang}
                type="button"
                onClick={() => setContentLang(lang)}
                className={`rounded border px-2 py-1.5 text-xs font-medium transition-colors ${
                  contentLang === lang
                    ? 'border-accent bg-accent/12 text-accent'
                    : 'border-border bg-surface text-ink-muted hover:text-ink'
                }`}
              >
                {lang === 'both'
                  ? uiLang === 'tr'
                    ? 'Türkçe + İngilizce'
                    : 'Both (TR + EN)'
                  : lang === 'tr'
                  ? 'Sadece Türkçe'
                  : 'English Only'}
              </button>
            ))}
          </div>
        </section>

        {/* Categories */}
        <section>
          <div className="mb-1.5 flex items-center justify-between">
            <h2 className="text-xs font-semibold text-ink">
              {uiLang === 'tr'
                ? 'İlgi Alanları (Seç + Öncelik Belirle)'
                : 'Interests (Select + Set Priority)'}
            </h2>
            <span className="text-[11px] text-ink-muted tabular-nums">
              {Object.keys(selected).length} / {categories.length}
            </span>
          </div>
          <div className="grid grid-cols-1 gap-1.5 sm:grid-cols-2">
            {categories.map((cat) => {
              const prio = selected[cat.id];
              const isSelected = Boolean(prio);
              return (
                <div
                  key={cat.id}
                  className={`flex items-center justify-between rounded border px-2.5 py-1.5 text-xs transition-colors ${
                    isSelected
                      ? 'border-accent/50 bg-accent/8 text-ink'
                      : 'border-border bg-surface text-ink-muted'
                  }`}
                >
                  <button
                    type="button"
                    onClick={() => toggleCat(cat.id)}
                    className="flex min-w-0 flex-1 items-center gap-2 text-left"
                  >
                    <span
                      className={`flex h-4 w-4 shrink-0 items-center justify-center rounded border ${
                        isSelected
                          ? 'border-accent bg-accent text-white'
                          : 'border-border bg-canvas'
                      }`}
                    >
                      {isSelected && <Check className="h-2.5 w-2.5" />}
                    </span>
                    <span className="truncate font-medium">
                      {uiLang === 'tr' ? cat.name_tr : cat.name_en}
                    </span>
                  </button>
                  {prio && (
                    <button
                      type="button"
                      onClick={() => cyclePriority(cat.id)}
                      title={uiLang === 'tr' ? 'Önceliği değiştir' : 'Change priority'}
                      className={`ml-2 shrink-0 rounded px-1.5 py-0.5 text-[10px] font-semibold ${
                        prio === 'high'
                          ? 'bg-accent/20 text-accent'
                          : prio === 'medium'
                          ? 'bg-subtle text-ink'
                          : 'bg-subtle text-ink-muted'
                      }`}
                    >
                      {priorityLabel(prio)}
                    </button>
                  )}
                </div>
              );
            })}
          </div>
        </section>

        {/* Technologies */}
        <section>
          <h2 className="mb-1.5 text-xs font-semibold text-ink">
            {uiLang === 'tr' ? 'Teknoloji ve Diller' : 'Technologies & Languages'}
          </h2>
          <div className="flex flex-wrap gap-1.5">
            {POPULAR_TECHNOLOGIES.map((tech) => {
              const active = techs.includes(tech);
              return (
                <button
                  key={tech}
                  type="button"
                  onClick={() => toggleTech(tech)}
                  className={`rounded border px-2 py-1 text-[11px] font-medium transition-colors ${
                    active
                      ? 'border-accent bg-accent/12 text-accent'
                      : 'border-border bg-surface text-ink-muted hover:text-ink'
                  }`}
                >
                  {tech}
                </button>
              );
            })}
          </div>
        </section>

        {/* Custom Keywords */}
        <section>
          <h2 className="mb-1.5 text-xs font-semibold text-ink">
            {uiLang === 'tr' ? 'Özel Anahtar Kelimeler' : 'Custom Keywords'}
          </h2>
          <div className="flex gap-1.5">
            <input
              type="text"
              value={kwInput}
              onChange={(e) => setKwInput(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  e.preventDefault();
                  addKeyword();
                }
              }}
              placeholder={uiLang === 'tr' ? 'Örn: Tauri, RAG, WebGPU' : 'e.g. Tauri, RAG, WebGPU'}
              className="flex-1 rounded border border-border bg-surface px-2.5 py-1.5 text-xs text-ink placeholder:text-ink-muted focus:border-accent focus:outline-none"
            />
            <button
              type="button"
              onClick={addKeyword}
              className="inline-flex items-center gap-1 rounded border border-border bg-surface px-2.5 py-1.5 text-xs font-medium text-ink hover:bg-subtle"
            >
              <Plus className="h-3.5 w-3.5" />
              <span>{uiLang === 'tr' ? 'Ekle' : 'Add'}</span>
            </button>
          </div>
          {keywords.length > 0 && (
            <div className="mt-2 flex flex-wrap gap-1.5">
              {keywords.map((kw) => (
                <span
                  key={kw}
                  className="inline-flex items-center gap-1 rounded bg-subtle px-2 py-0.5 text-[11px] text-ink"
                >
                  <span>{kw}</span>
                  <button
                    type="button"
                    onClick={() => setKeywords((prev) => prev.filter((k) => k !== kw))}
                    aria-label={`Remove ${kw}`}
                    className="text-ink-muted hover:text-ink"
                  >
                    <X className="h-3 w-3" />
                  </button>
                </span>
              ))}
            </div>
          )}
        </section>
      </div>

      <div className="flex items-center justify-between gap-2 border-t border-border bg-surface px-4 py-2.5">
        <button
          type="button"
          onClick={() =>
            void onComplete({
              interests: [
                { category_id: 'ai', priority: 'high', enabled: true },
                { category_id: 'software-engineering', priority: 'high', enabled: true },
                { category_id: 'hackathons', priority: 'high', enabled: true },
              ],
              hidden_categories: [],
              followed_technologies: [],
              custom_keywords: [],
              content_language: contentLang,
              ui_language: uiLang,
              onboarding_completed: true,
            })
          }
          disabled={saving}
          className="rounded border border-border bg-canvas px-3 py-1.5 text-xs font-medium text-ink-muted hover:bg-subtle hover:text-ink disabled:opacity-50"
        >
          {dict.skipSetup}
        </button>
        <button
          type="button"
          onClick={handleSave}
          disabled={saving}
          className="rounded bg-accent px-4 py-1.5 text-xs font-semibold text-white transition-colors hover:bg-accent-hover focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent disabled:opacity-50"
        >
          {saving ? '...' : dict.finishSetup}
        </button>
      </div>
    </div>
  );
}
