export type PriorityLevel = 'high' | 'medium' | 'low';
export type SourcePreference = 'followed' | 'neutral' | 'excluded';
export type ContentLanguage = 'tr' | 'en' | 'both';
export type UiLanguage = 'tr' | 'en';
export type FeedMode = 'personalized' | 'all';
export type DisplayMode = 'compact' | 'expanded';
export type WindowMode = 'normal' | 'always_on_top' | 'desktop_only';
export type ThemeMode = 'dark' | 'light';
export type EventFormat = 'online' | 'in_person' | 'hybrid' | 'unknown';
export type EventStatus = 'upcoming' | 'ongoing' | 'completed';

export interface Interest {
  category_id: string;
  priority: PriorityLevel;
  enabled: boolean;
}

export interface CategoryMeta {
  id: string;
  name_en: string;
  name_tr: string;
  group: string;
}

export interface WindowSettings {
  x: number | null;
  y: number | null;
  compact_width: number;
  compact_height: number;
  expanded_width: number;
  expanded_height: number;
  display_mode: DisplayMode;
  window_mode: WindowMode;
}

export interface NotificationSettings {
  enabled: boolean;
  news_enabled: boolean;
  hackathons_enabled: boolean;
  deadline_reminders: boolean;
  last_burst_at: number;
}

export interface UserPreferences {
  onboarding_completed: boolean;
  theme: ThemeMode;
  ui_language: UiLanguage;
  content_language: ContentLanguage;
  active_feed_mode: FeedMode;
  refresh_interval_min: 5 | 15 | 30 | 60;
  autostart: boolean;
  initial_sync_done: boolean;
  notifications: NotificationSettings;
  window: WindowSettings;
}

export interface SourceRecord {
  id: string;
  name: string;
  url: string;
  source_type: string;
  kind: 'news' | 'event';
  language: 'tr' | 'en';
  default_categories: string[];
  enabled: boolean;
  preference: SourcePreference;
  is_custom: boolean;
  etag: string | null;
  last_modified: string | null;
  last_fetched_at: number | null;
  last_success_at: number | null;
  last_error: string | null;
  consecutive_failures: number;
  next_retry_at: number | null;
}

export interface ArticleRecord {
  id: string;
  canonical_url: string;
  canonical_url_hash: string;
  title: string;
  normalized_title: string;
  summary: string | null;
  source_id: string;
  source_name: string;
  language: 'tr' | 'en';
  categories: string[];
  tags: string[];
  published_at: number;
  fetched_at: number;
  is_read: boolean;
  is_saved: boolean;
  duplicate_sources: string[];
}

export interface RankedArticle extends ArticleRecord {
  score: number;
  match_reasons: string[];
}

export interface EventRecord {
  id: string;
  external_id: string | null;
  title: string;
  organizer: string | null;
  location: string | null;
  country: string | null;
  is_turkiye: boolean;
  format: EventFormat;
  application_deadline: number | null;
  start_date: number | null;
  end_date: number | null;
  requirements: string | null;
  categories: string[];
  registration_url: string;
  source_id: string;
  source_name: string;
  student_friendly: boolean;
  is_saved: boolean;
  is_user_added: boolean;
  fetched_at: number;
}

export interface EventView extends EventRecord {
  status: EventStatus;
  accepting_applications: boolean;
}

export interface EventPlatformInfo {
  id: string;
  name: string;
  region: string;
  portal_url: string;
  integration_status: 'api_active' | 'manual_portal';
  note_tr: string;
  note_en: string;
}

export interface SyncStatus {
  is_syncing: boolean;
  offline: boolean;
  last_success_at: number | null;
  last_error: string | null;
  sources_checked: number;
  sources_failed: number;
}

export interface BootstrapPayload {
  preferences: UserPreferences;
  interests: Interest[];
  hidden_categories: string[];
  followed_technologies: string[];
  custom_keywords: string[];
  categories: CategoryMeta[];
  sources: SourceRecord[];
  sync_status: SyncStatus;
}
