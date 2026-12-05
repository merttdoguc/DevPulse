import { invoke } from '@tauri-apps/api/core';
import type {
  ArticleRecord,
  BootstrapPayload,
  DisplayMode,
  EventPlatformInfo,
  EventView,
  FeedMode,
  Interest,
  RankedArticle,
  SourceRecord,
  UserPreferences,
  WindowMode,
} from '../types/models';

export const api = {
  getBootstrap: () => invoke<BootstrapPayload>('get_bootstrap'),
  getArticles: (mode: FeedMode) => invoke<RankedArticle[]>('get_articles', { mode }),
  getSavedArticles: () => invoke<ArticleRecord[]>('get_saved_articles'),
  setArticleRead: (id: string, isRead: boolean) =>
    invoke<void>('set_article_read', { id, isRead }),
  setArticleSaved: (id: string, isSaved: boolean) =>
    invoke<void>('set_article_saved', { id, isSaved }),
  getEvents: () => invoke<EventView[]>('get_events'),
  getEventPlatforms: () => invoke<EventPlatformInfo[]>('get_event_platform_directory'),
  setEventSaved: (id: string, isSaved: boolean) =>
    invoke<void>('set_event_saved', { id, isSaved }),
  addUserEvent: (input: {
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
  }) => invoke<void>('add_user_event', { input }),
  deleteUserEvent: (id: string) => invoke<void>('delete_user_event', { id }),
  savePersonalization: (payload: {
    interests: Interest[];
    hidden_categories: string[];
    followed_technologies: string[];
    custom_keywords: string[];
    content_language: string;
    ui_language: string;
    onboarding_completed: boolean;
  }) => invoke<UserPreferences>('save_personalization', { payload }),
  savePreferences: (prefs: UserPreferences) =>
    invoke<UserPreferences>('save_preferences', { prefs }),
  setActiveFeedMode: (mode: FeedMode) =>
    invoke<UserPreferences>('set_active_feed_mode', { mode }),
  setDisplayMode: (displayMode: DisplayMode) =>
    invoke<UserPreferences>('set_display_mode', { displayMode }),
  setWindowMode: (windowMode: WindowMode) =>
    invoke<UserPreferences>('set_window_mode', { windowMode }),
  updateSourcePreference: (sourceId: string, enabled: boolean, preference: string) =>
    invoke<SourceRecord[]>('update_source_preference', { sourceId, enabled, preference }),
  addCustomSource: (name: string, url: string, language: string, kind: string) =>
    invoke<SourceRecord[]>('add_custom_source', { name, url, language, kind }),
  deleteCustomSource: (sourceId: string) =>
    invoke<SourceRecord[]>('delete_custom_source', { sourceId }),
  triggerRefresh: () => invoke<void>('trigger_refresh'),
  openExternalUrl: (url: string) => invoke<void>('open_external_url', { url }),
  sendTestNotification: () => invoke<void>('send_test_notification'),
  hideToTray: () => invoke<void>('hide_to_tray'),
  exitApp: () => invoke<void>('exit_app'),
};
