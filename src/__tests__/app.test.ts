import { describe, expect, it } from 'vitest';
import { getCategoryLabel, POPULAR_TECHNOLOGIES } from '../types/categories';
import { MESSAGES } from '../lib/i18n';
import type { CategoryMeta } from '../types/models';

const SAMPLE_CATEGORIES: CategoryMeta[] = [
  { id: 'ai', name_en: 'Artificial Intelligence', name_tr: 'Yapay Zeka', group: 'AI & Data' },
  { id: 'hackathons', name_en: 'Hackathons', name_tr: 'Hackathonlar', group: 'Opportunities' },
];

describe('DevPulse frontend helpers', () => {
  it('resolves Turkish and English category labels', () => {
    expect(getCategoryLabel('ai', SAMPLE_CATEGORIES, 'tr')).toBe('Yapay Zeka');
    expect(getCategoryLabel('ai', SAMPLE_CATEGORIES, 'en')).toBe('Artificial Intelligence');
    expect(getCategoryLabel('unknown', SAMPLE_CATEGORIES, 'tr')).toBe('unknown');
  });

  it('provides matching i18n keys for TR and EN', () => {
    expect(Object.keys(MESSAGES.tr)).toEqual(Object.keys(MESSAGES.en));
    expect(Object.keys(MESSAGES.tr.tabs)).toEqual(Object.keys(MESSAGES.en.tabs));
  });

  it('includes core technologies for onboarding', () => {
    expect(POPULAR_TECHNOLOGIES).toContain('Rust');
    expect(POPULAR_TECHNOLOGIES).toContain('TypeScript');
    expect(POPULAR_TECHNOLOGIES).toContain('Spring Boot');
  });
});
