// Настройки интерфейса отделены от состояния записей и навигации.
export const settingsState = $state({
  theme: "dark" as "dark",
  language: "ru" as "ru",
  autoLockMinutes: 5,
  lockOnMinimize: true,
  clipboardClearSeconds: 30
});