import type { CategoryMeta, UiLanguage } from '../types/models';

export const POPULAR_TECHNOLOGIES = [
  'Rust',
  'TypeScript',
  'Python',
  'Java',
  'Spring Boot',
  'React',
  'Next.js',
  'Tailwind CSS',
  'Docker',
  'Kubernetes',
  'PostgreSQL',
  'SQLite',
  'PyTorch',
  'Linux',
  'Go',
  'C++',
  'Flutter',
] as const;

export function getCategoryLabel(
  catId: string,
  categories: CategoryMeta[],
  lang: UiLanguage
): string {
  const found = categories.find((c) => c.id === catId);
  if (!found) return catId;
  return lang === 'tr' ? found.name_tr : found.name_en;
}
