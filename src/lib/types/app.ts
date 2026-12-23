export type AppSection = "overview" | "all" | "favorites" | "generator" | "security" | "settings";
export type ToastVariant = "success" | "warning" | "error";

// Единый источник навигации для Sidebar и заголовка страницы.
export const APP_NAVIGATION: ReadonlyArray<{
  id: AppSection;
  label: string;
  icon: string;
}> = [
  { id: "overview", label: "Обзор", icon: "grid" },
  { id: "all", label: "Все записи", icon: "layers" },
  { id: "favorites", label: "Избранное", icon: "star" },
  { id: "generator", label: "Генератор паролей", icon: "key" },
  { id: "security", label: "Безопасность", icon: "shield" },
  { id: "settings", label: "Настройки", icon: "settings" }
];