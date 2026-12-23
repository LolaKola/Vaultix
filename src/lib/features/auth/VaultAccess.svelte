<script lang="ts">
    import PasswordInput from "$lib/components/ui/PasswordInput.svelte";

    import {
        createVault,
        unlockVault
    } from "$lib/services/commands";

    import type {
        VaultRuntimeStatusDto
    } from "$lib/types/ipc";

    type AccessScreen = "welcome" | "create" | "unlock";

    let {
        onPreview,
        onAuthenticated
    }: {
        onPreview: () => void;
        onAuthenticated: (status: VaultRuntimeStatusDto) => void | Promise<void>;
    } = $props();

    let screen = $state<AccessScreen>("welcome");
    let message = $state("");
    let isSubmitting = $state(false);

    // Переключаем экраны без сохранения введённых паролей в состоянии компонента.
    function navigate(next: AccessScreen): void {
        screen = next;
        message = "";
    }

    // Создание Vault. Значения читаются из формы только непосредственно перед IPC.
    async function handleCreateSubmit(event: SubmitEvent): Promise<void> {
        event.preventDefault();

        const form = event.currentTarget;

        if (!(form instanceof HTMLFormElement) || isSubmitting) {
            return;
        }

        const formData = new FormData(form);

        const masterPassword = formData.get("master-password");
        const confirmPassword = formData.get("confirm-password");

        if (
            typeof masterPassword !== "string"
            || typeof confirmPassword !== "string"
        ) {
            message = "Не удалось прочитать поля мастер-пароля.";

            form.reset();

            return;
        }

        if (masterPassword !== confirmPassword) {
            message = "Мастер-пароли не совпадают.";

            form.reset();

            return;
        }

        isSubmitting = true;
        message = "";

        try {
            const status = await createVault(
                masterPassword,
                confirmPassword
            );

            // Очищаем поля сразу после завершения IPC.
            form.reset();

            await onAuthenticated(status);
        } catch (error: unknown) {
            form.reset();

            message = error instanceof Error
                ? error.message
                : "Не удалось создать хранилище.";
        } finally {
            isSubmitting = false;
        }
    }

    // Разблокировка существующего Vault.
    async function handleUnlockSubmit(event: SubmitEvent): Promise<void> {
        event.preventDefault();

        const form = event.currentTarget;

        if (!(form instanceof HTMLFormElement) || isSubmitting) {
            return;
        }

        const formData = new FormData(form);
        const masterPassword = formData.get("unlock-password");

        if (typeof masterPassword !== "string") {
            message = "Введите мастер-пароль.";

            form.reset();

            return;
        }

        isSubmitting = true;
        message = "";

        try {
            const status = await unlockVault(masterPassword);

            // Не оставляем пароль в поле после успешной или неуспешной попытки.
            form.reset();

            await onAuthenticated(status);
        } catch (error: unknown) {
            form.reset();

            message = error instanceof Error
                ? error.message
                : "Не удалось разблокировать хранилище.";
        } finally {
            isSubmitting = false;
        }
    }
</script>

<main class="access-shell">
    <header class="access-header">
        <button
        class="access-brand"
        type="button"
        aria-label="Вернуться на начальный экран"
        onclick={() => navigate("welcome")}
        >
        <span class="access-brand-mark">V</span>
        <span class="access-brand-name">vaultix</span>
        <span class="access-brand-version">0.1</span>
        </button>

        <div class="access-header-right">
        <span class="access-local-label">
            <span></span>
            LOCAL FIRST
        </span>

        <span class="access-header-divider"></span>

        <span class="access-version">Windows Edition</span>
        </div>
    </header>

    {#if screen === "welcome"}
        <section class="access-main">
        <div class="access-intro">
            <div class="access-eyebrow">
            <span></span>
            ВАША ЦИФРОВАЯ БЕЗОПАСНОСТЬ
            </div>

            <h1>
            Ваши пароли.
            <span>Под вашей защитой.</span>
            </h1>

            <p class="access-description">
            Единое пространство для ваших учётных записей,
            личных данных и цифровой приватности.
            </p>

            <div class="access-actions">
            <button
                type="button"
                class="access-primary"
                onclick={() => navigate("create")}
            >
                <svg viewBox="0 0 24 24">
                <path d="M12 5v14M5 12h14"/>
                </svg>
                Создать хранилище
            </button>

            <button
                type="button"
                class="access-secondary"
                onclick={() => navigate("unlock")}
            >
                <svg viewBox="0 0 24 24">
                <rect x="4" y="10" width="16" height="11" rx="2"/>
                <path d="M8 10V7a4 4 0 0 1 8 0v3"/>
                </svg>
                У меня уже есть хранилище
            </button>
            </div>

            <div class="access-benefits">
            <div class="access-benefit">
                <span class="access-benefit-check">✓</span>
                Локальное хранение
            </div>

            <div class="access-benefit">
                <span class="access-benefit-check">✓</span>
                Приватность по умолчанию
            </div>

            <div class="access-benefit">
                <span class="access-benefit-check">✓</span>
                Контроль над своими данными
            </div>
            </div>

            <button
            type="button"
            class="access-preview"
            onclick={onPreview}
            >
            Посмотреть демонстрационный Dashboard
            <svg viewBox="0 0 24 24">
                <path d="M5 12h14m-6-6 6 6-6 6"/>
            </svg>
            </button>
        </div>

        <div class="access-visual">
            <div class="visual-orbit orbit-one"></div>
            <div class="visual-orbit orbit-two"></div>
            <div class="visual-orbit orbit-three"></div>

            <div class="visual-glow"></div>

            <div class="visual-vault">
            <div class="visual-vault-inner">
                <div class="visual-vault-lock">
                <svg viewBox="0 0 64 64" fill="none">
                    <rect
                    x="11"
                    y="27"
                    width="42"
                    height="30"
                    rx="7"
                    stroke="currentColor"
                    stroke-width="2.5"
                    />
                    <path
                    d="M20 27V19C20 12.373 25.373 7 32 7C38.627 7 44 12.373 44 19V27"
                    stroke="currentColor"
                    stroke-width="2.5"
                    stroke-linecap="round"
                    />
                    <circle
                    cx="32"
                    cy="40"
                    r="4"
                    fill="currentColor"
                    />
                    <path
                    d="M32 44V49"
                    stroke="currentColor"
                    stroke-width="2.5"
                    stroke-linecap="round"
                    />
                </svg>
                </div>
            </div>
            </div>

            <div class="visual-floating-card card-top">
            <div class="floating-card-icon">
                <svg viewBox="0 0 24 24">
                <path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/>
                <path d="m9 12 2 2 4-4"/>
                </svg>
            </div>
            <div>
                <strong>Ваши данные</strong>
                <span>Под вашим контролем</span>
            </div>
            <span class="floating-status"></span>
            </div>

            <div class="visual-floating-card card-bottom">
            <div class="floating-card-icon purple">
                <svg viewBox="0 0 24 24">
                <circle cx="8" cy="15" r="5"/>
                <path d="m12 11 9-8M17 6l3 3"/>
                </svg>
            </div>
            <div>
                <strong>Один ключ</strong>
                <span>Доступ к хранилищу</span>
            </div>
            </div>

            <div class="visual-caption">
            <span>01 / PRIVATE BY DESIGN</span>
            <span>VAULTIX SECURITY
                <i></i>
            </span>
            </div>
        </div>
        </section>

    {:else if screen === "create"}
        <section class="auth-workspace">
        <div class="auth-back-row">
            <button type="button" onclick={() => navigate("welcome")}>
            <svg viewBox="0 0 24 24">
                <path d="m15 18-6-6 6-6"/>
            </svg>
            Назад
            </button>

            <span>НОВОЕ ХРАНИЛИЩЕ</span>
        </div>

        <div class="auth-form-card">
            <div class="auth-form-symbol">
            <svg viewBox="0 0 24 24">
                <rect x="3" y="10" width="18" height="11" rx="2"/>
                <path d="M7 10V7a5 5 0 0 1 10 0v3"/>
            </svg>
            </div>

            <div class="auth-form-step">ШАГ 01 <span> / 02</span></div>

            <h1>Создайте своё хранилище</h1>
            <p class="auth-form-description">
            Придумайте мастер-пароль. Он будет использоваться
            для получения ключа доступа к вашему хранилищу.
            </p>

            <form class="auth-form" onsubmit={handleCreateSubmit}>
                <PasswordInput
                    id="master-password"
                    name="master-password"
                    label="Мастер-пароль"
                    placeholder="Введите мастер-пароль"
                    autocomplete="new-password"
                    minLength={12}
                    required
                />

                <div class="auth-password-requirements">
                    <span>Рекомендации по мастер-паролю</span>
                    <div><i></i> Не менее 12 символов</div>
                    <div><i></i> Используйте уникальный пароль</div>
                    <div><i></i> Не используйте пароль от других сервисов</div>
                </div>

                <PasswordInput
                    id="confirm-password"
                    name="confirm-password"
                    label="Подтверждение мастер-пароля"
                    placeholder="Повторите мастер-пароль"
                    autocomplete="new-password"
                    minLength={12}
                    required
                />

                <div class="auth-prototype-warning">
                    <svg viewBox="0 0 24 24">
                        <path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/>
                        <path d="m9 12 2 2 4-4"/>
                    </svg>

                    <span>
                        Мастер-пароль обрабатывается локальным Rust Backend.
                        В открытом виде он не сохраняется в базе данных.
                    </span>
                </div>

                <button
                    class="auth-submit"
                    type="submit"
                    disabled={isSubmitting}
                    aria-busy={isSubmitting}
                >
                    {isSubmitting ? "Создание хранилища..." : "Создать хранилище"}

                    <svg viewBox="0 0 24 24">
                        <path d="M5 12h14m-6-6 6 6-6 6"/>
                    </svg>
                </button>
            </form>

            {#if message}
            <div class="auth-message auth-message-error" role="alert">
                {message}
            </div>
            {/if}
        </div>

        <div class="auth-bottom-note">
            <span>VAULTIX</span>
            <span>ВАШИ ДАННЫЕ ПРИНАДЛЕЖАТ ТОЛЬКО ВАМ</span>
        </div>
        </section>

    {:else}
        <section class="auth-workspace">
        <div class="auth-back-row">
            <button type="button" onclick={() => navigate("welcome")}>
            <svg viewBox="0 0 24 24">
                <path d="m15 18-6-6 6-6"/>
            </svg>
            Назад
            </button>

            <span>ДОСТУП К ХРАНИЛИЩУ</span>
        </div>

        <div class="auth-form-card unlock-card">
            <div class="auth-form-symbol">
            <svg viewBox="0 0 24 24">
                <rect x="3" y="10" width="18" height="11" rx="2"/>
                <path d="M7 10V7a5 5 0 0 1 10 0v3"/>
            </svg>
            </div>

            <div class="auth-form-step">ВАШЕ ХРАНИЛИЩЕ</div>

            <h1>С возвращением</h1>
            <p class="auth-form-description">
            Введите мастер-пароль, чтобы получить доступ
            к вашему хранилищу.
            </p>

            <form class="auth-form" onsubmit={handleUnlockSubmit}>
                <PasswordInput
                    id="unlock-password"
                    name="unlock-password"
                    label="Мастер-пароль"
                    placeholder="Введите мастер-пароль"
                    autocomplete="current-password"
                    required
                />

                <div class="unlock-hint">
                    <svg viewBox="0 0 24 24">
                        <path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/>
                    </svg>

                    Проверка мастер-пароля и получение ключа выполняются Rust Backend.
                </div>

                <div class="auth-prototype-warning">
                    <svg viewBox="0 0 24 24">
                        <path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/>
                        <path d="m9 12 2 2 4-4"/>
                    </svg>

                    <span>
                        После успешной проверки хранилище будет открыто
                        в текущей сессии приложения.
                    </span>
                </div>

                <button
                    class="auth-submit"
                    type="submit"
                    disabled={isSubmitting}
                    aria-busy={isSubmitting}
                >
                    {isSubmitting ? "Разблокировка..." : "Разблокировать хранилище"}

                    <svg viewBox="0 0 24 24">
                        <path d="M5 12h14m-6-6 6 6-6 6"/>
                    </svg>
                </button>
            </form>

            {#if message}
            <div class="auth-message auth-message-error" role="alert">
                {message}
            </div>
            {/if}

            <button
            type="button"
            class="auth-create-link"
            onclick={() => navigate("create")}
            >
            Ещё нет хранилища? Создать новое
            </button>
        </div>

        <div class="auth-bottom-note">
            <span>VAULTIX</span>
            <span>ВАШИ ДАННЫЕ ПРИНАДЛЕЖАТ ТОЛЬКО ВАМ</span>
        </div>
        </section>
    {/if}

    <footer class="access-footer">
        <span>© 2026 VAULTIX</span>
        <span>PRIVACY BY DESIGN</span>
        <span>VERSION 0.1.0</span>
    </footer>
</main>