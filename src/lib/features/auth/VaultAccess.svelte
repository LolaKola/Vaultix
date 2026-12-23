
<script lang="ts">
    type AccessScreen = "welcome" | "create" | "unlock";

    let { onPreview }: { onPreview: () => void } = $props();

    let screen = $state<AccessScreen>("welcome");
    let passwordVisible = $state(false);
    let confirmVisible = $state(false);
    let message = $state("");

    // Переключаем экраны без передачи секретных данных между компонентами.
    function navigate(next: AccessScreen) {
        screen = next;
        message = "";
        passwordVisible = false;
        confirmVisible = false;
    }

    // Обрабатываем только демонстрационную отправку формы.
    // Значения полей не читаются, не копируются в состояние и не сохраняются.
    function handleDemoSubmit(event: SubmitEvent) {
        event.preventDefault();
        
        const form = event.currentTarget;
        
        if (form instanceof HTMLFormElement) {
            form.reset();
        }

        passwordVisible = false;
        confirmVisible = false;

        message = "Демонстрационный режим: введённые значения очищены. Подключение Backend ещё не выполнено.";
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

            <form class="auth-form" onsubmit={handleDemoSubmit}>
            <label class="auth-input-label" for="master-password">
                Мастер-пароль
            </label>

            <div class="auth-input-wrap">
                <input
                id="master-password"
                name="master-password"
                type={passwordVisible ? "text" : "password"}
                placeholder="Введите мастер-пароль"
                autocomplete="new-password"
                minlength="12"
                required
                />

                <button
                type="button"
                class="auth-visibility"
                aria-label={passwordVisible ? "Скрыть пароль" : "Показать пароль"}
                onclick={() => passwordVisible = !passwordVisible}
                >
                {#if passwordVisible}
                    <svg viewBox="0 0 24 24">
                    <path d="M3 3 21 21"/>
                    <path d="M10.6 10.6a2 2 0 0 0 2.8 2.8"/>
                    <path d="M9.9 5.2A11 11 0 0 1 12 5c5 0 8.5 3.5 10 7-0.5 1.2-1.2 2.2-2 3.1M6.2 6.2C3.9 7.5 2.6 9.5 2 12c1.5 3.5 5 7 10 7 1.3 0 2.5-.3 3.6-.7"/>
                    </svg>
                {:else}
                    <svg viewBox="0 0 24 24">
                    <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7Z"/>
                    <circle cx="12" cy="12" r="3"/>
                    </svg>
                {/if}
                </button>
            </div>

            <div class="auth-password-requirements">
                <span>Минимальные требования</span>
                <div><i></i> Не менее 12 символов</div>
                <div><i></i> Используйте разные типы символов</div>
                <div><i></i> Не используйте повторяющиеся пароли</div>
            </div>

            <label class="auth-input-label" for="confirm-password">
                Подтверждение мастер-пароля
            </label>

            <div class="auth-input-wrap">
                <input
                id="confirm-password"
                name="confirm-password"
                type={confirmVisible ? "text" : "password"}
                placeholder="Повторите мастер-пароль"
                autocomplete="new-password"
                minlength="12"
                required
                />

                <button
                type="button"
                class="auth-visibility"
                aria-label={confirmVisible ? "Скрыть пароль" : "Показать пароль"}
                onclick={() => confirmVisible = !confirmVisible}
                >
                <svg viewBox="0 0 24 24">
                    <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7Z"/>
                    <circle cx="12" cy="12" r="3"/>
                </svg>
                </button>
            </div>

            <div class="auth-prototype-warning">
                <svg viewBox="0 0 24 24">
                <circle cx="12" cy="12" r="9"/>
                <path d="M12 11v5M12 8h.01"/>
                </svg>
                <span>
                Прототип интерфейса. Не вводите настоящий пароль:
                криптографический Backend пока не подключён.
                </span>
            </div>

            <button class="auth-submit" type="submit">
                Проверить форму
                <svg viewBox="0 0 24 24">
                <path d="M5 12h14m-6-6 6 6-6 6"/>
                </svg>
            </button>
            </form>

            {#if message}
            <div class="auth-message" role="status">{message}</div>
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

            <form class="auth-form" onsubmit={handleDemoSubmit}>
            <label class="auth-input-label" for="unlock-password">
                Мастер-пароль
            </label>

            <div class="auth-input-wrap">
                <input
                id="unlock-password"
                name="unlock-password"
                type={passwordVisible ? "text" : "password"}
                placeholder="Введите мастер-пароль"
                autocomplete="current-password"
                required
                />

                <button
                type="button"
                class="auth-visibility"
                aria-label={passwordVisible ? "Скрыть пароль" : "Показать пароль"}
                onclick={() => passwordVisible = !passwordVisible}
                >
                {#if passwordVisible}
                    <svg viewBox="0 0 24 24">
                    <path d="M3 3 21 21"/>
                    <path d="M10.6 10.6a2 2 0 0 0 2.8 2.8"/>
                    <path d="M9.9 5.2A11 11 0 0 1 12 5c5 0 8.5 3.5 10 7-0.5 1.2-1.2 2.2-2 3.1M6.2 6.2C3.9 7.5 2.6 9.5 2 12c1.5 3.5 5 7 10 7 1.3 0 2.5-.3 3.6-.7"/>
                    </svg>
                {:else}
                    <svg viewBox="0 0 24 24">
                    <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7Z"/>
                    <circle cx="12" cy="12" r="3"/>
                    </svg>
                {/if}
                </button>
            </div>

            <div class="unlock-hint">
                <svg viewBox="0 0 24 24">
                <path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/>
                </svg>
                Доступ к данным должен проверяться Backend.
            </div>

            <div class="auth-prototype-warning">
                <svg viewBox="0 0 24 24">
                <circle cx="12" cy="12" r="9"/>
                <path d="M12 11v5M12 8h.01"/>
                </svg>
                <span>
                Это демонстрационная форма. Не используйте
                настоящий мастер-пароль до подключения Backend.
                </span>
            </div>

            <button class="auth-submit" type="submit">
                Проверить форму
                <svg viewBox="0 0 24 24">
                <path d="M5 12h14m-6-6 6 6-6 6"/>
                </svg>
            </button>
            </form>

            {#if message}
            <div class="auth-message" role="status">{message}</div>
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
