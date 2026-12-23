<script lang="ts">
  import { generatePassword as generatePasswordCommand } from "$lib/services/commands";
  import type { GeneratePasswordRequestDto } from "$lib/types/ipc";
  import { copySecretToClipboard } from "$lib/services/clipboard.service";
  import { settingsState } from "$lib/stores/settings.svelte";

  let length = $state(24);
  let uppercase = $state(true);
  let lowercase = $state(true);
  let numbers = $state(true);
  let symbols = $state(true);

  let generatedPassword = $state("");
  let passwordVisible = $state(true);
  let isGenerating = $state(false);
  let errorMessage = $state("");
  let copyMessage = $state("");

  // Количество выбранных наборов выводится из флагов, а не хранится отдельно.
  let enabledGroupCount = $derived(
    [uppercase, lowercase, numbers, symbols].filter(Boolean).length
  );

  async function generate(): Promise<void> {
    errorMessage = "";
    copyMessage = "";
    generatedPassword = "";
    passwordVisible = true;

    if (enabledGroupCount === 0) {
      errorMessage = "Выберите хотя бы одну группу символов.";
      return;
    }

    const request: GeneratePasswordRequestDto = {
      length,
      uppercase,
      lowercase,
      numbers,
      symbols
    };

    isGenerating = true;

    try {
      // Секрет создаётся в Rust Backend, а не через Math.random() в браузере.
      const result = await generatePasswordCommand(request);
      generatedPassword = result.password;
    } catch (error: unknown) {
      errorMessage =
        error instanceof Error
          ? error.message
          : "Не удалось связаться с генератором Rust Backend.";
    } finally {
      isGenerating = false;
    }
  }

  async function copyPassword(): Promise<void> {
    if (!generatedPassword) return;

    copyMessage = "";

    try {
      const result = await copySecretToClipboard(
        generatedPassword,
        settingsState.clipboardClearSeconds,
        true
      );

      copyMessage = result.ownershipGuarded
        ? `Пароль скопирован. Автоочистка через ${result.clearAfterSeconds} с.`
        : `Пароль скопирован. Проверка текущего текста через ${result.clearAfterSeconds} с.`;
    } catch (error: unknown) {
      copyMessage =
        error instanceof Error
          ? error.message
          : "Не удалось скопировать пароль.";
    }
  }
</script>

<section class="password-generator" aria-labelledby="generator-title">
  <div class="generator-heading">
    <div>
      <span class="dashboard-overline">ИНСТРУМЕНТЫ VAULTIX</span>
      <h1 id="generator-title">Генератор паролей</h1>
      <p>Создавайте случайные пароли с нужной длиной и набором символов.</p>
    </div>

    <span class="generator-engine-badge"><span></span> RUST BACKEND</span>
  </div>

  <div class="generator-layout">
    <section class="generator-panel" aria-label="Параметры генерации">
      <div class="generator-section-heading">
        <div>
          <span class="generator-section-index">01</span>
          <h2>Параметры пароля</h2>
        </div>
        <span class="generator-selection-count">{enabledGroupCount} из 4 наборов</span>
      </div>

      <div class="generator-length-control">
        <div class="generator-control-heading">
          <label for="generator-length">Длина пароля</label>
          <output for="generator-length">{length} символов</output>
        </div>

        <input
          id="generator-length"
          class="generator-range"
          type="range"
          min="8"
          max="128"
          step="1"
          bind:value={length}
          aria-label="Длина пароля от 8 до 128 символов"
        />

        <div class="generator-range-labels">
          <span>8 символов</span>
          <span>128 символов</span>
        </div>
      </div>

      <fieldset class="generator-character-options">
        <legend>Используемые символы</legend>

        <label class={uppercase ? "generator-option option-enabled" : "generator-option"}>
          <input type="checkbox" bind:checked={uppercase} />
          <span class="generator-option-check" aria-hidden="true"></span>
          <span class="generator-option-copy">
            <strong>Заглавные буквы</strong>
            <small>A B C … Z</small>
          </span>
        </label>

        <label class={lowercase ? "generator-option option-enabled" : "generator-option"}>
          <input type="checkbox" bind:checked={lowercase} />
          <span class="generator-option-check" aria-hidden="true"></span>
          <span class="generator-option-copy">
            <strong>Строчные буквы</strong>
            <small>a b c … z</small>
          </span>
        </label>

        <label class={numbers ? "generator-option option-enabled" : "generator-option"}>
          <input type="checkbox" bind:checked={numbers} />
          <span class="generator-option-check" aria-hidden="true"></span>
          <span class="generator-option-copy">
            <strong>Цифры</strong>
            <small>0 1 2 … 9</small>
          </span>
        </label>

        <label class={symbols ? "generator-option option-enabled" : "generator-option"}>
          <input type="checkbox" bind:checked={symbols} />
          <span class="generator-option-check" aria-hidden="true"></span>
          <span class="generator-option-copy">
            <strong>Специальные символы</strong>
            <small>! @ # $ % &amp; *</small>
          </span>
        </label>
      </fieldset>

      {#if enabledGroupCount === 0}
        <p class="generator-inline-warning" role="alert">
          Выберите хотя бы одну группу символов.
        </p>
      {/if}

      <div class="generator-result-heading">
        <div>
          <span class="generator-section-index">02</span>
          <h2>Сгенерированный пароль</h2>
        </div>
        <button
          type="button"
          class="generator-visibility-button"
          onclick={() => (passwordVisible = !passwordVisible)}
          disabled={!generatedPassword}
        >
          {passwordVisible ? "Скрыть" : "Показать"}
        </button>
      </div>

      <div class="generator-result-field">
        <input
          type={passwordVisible ? "text" : "password"}
          value={generatedPassword}
          readonly
          placeholder="Нажмите «Сгенерировать пароль»"
          autocomplete="off"
          autocapitalize="off"
          spellcheck="false"
          aria-label="Сгенерированный пароль"
        />
        <span class="generator-result-lock" aria-hidden="true">
          <svg viewBox="0 0 24 24">
            <rect x="4" y="10" width="16" height="11" rx="2"/>
            <path d="M8 10V7a4 4 0 1 1 8 0v3"/>
          </svg>
        </span>
      </div>

      {#if errorMessage}
        <p class="generator-feedback generator-feedback-error" role="alert">{errorMessage}</p>
      {/if}

      {#if copyMessage}
        <p class="generator-feedback" role="status">{copyMessage}</p>
      {/if}

      <div class="generator-actions">
        <button
          type="button"
          class="generator-primary-button"
          onclick={generate}
          disabled={isGenerating || enabledGroupCount === 0}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M20 7v5h-5M4 17v-5h5"/>
            <path d="M5.6 9A7 7 0 0 1 18 6l2 6M4 12l2 6a7 7 0 0 0 12.4-3"/>
          </svg>
          {isGenerating ? "Генерация..." : "Сгенерировать пароль"}
        </button>

        <button
          type="button"
          class="generator-copy-button"
          onclick={copyPassword}
          disabled={!generatedPassword}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <rect x="8" y="8" width="12" height="12" rx="2"/>
            <path d="M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3"/>
          </svg>
          Копировать
        </button>
      </div>
    </section>

    <aside class="generator-info-panel">
      <div class="generator-info-icon">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M12 3 20 6v5c0 5-3.4 8.5-8 10-4.6-1.5-8-5-8-10V6l8-3Z"/>
          <path d="m9 12 2 2 4-4"/>
        </svg>
      </div>

      <span class="generator-info-overline">ЛОКАЛЬНАЯ ГЕНЕРАЦИЯ</span>
      <h2>Случайность на стороне Rust</h2>
      <p>
        Пароль создаётся в Rust Backend с использованием системного
        источника криптографически случайных байтов. JavaScript RNG
        не участвует в генерации.
      </p>

      <div class="generator-info-divider"></div>

      <div class="generator-info-row">
        <span>Длина</span>
        <strong>8–128 символов</strong>
      </div>
      <div class="generator-info-row">
        <span>Наборы символов</span>
        <strong>4 группы</strong>
      </div>
      <div class="generator-info-row">
        <span>Гарантия групп</span>
        <strong>По одному символу</strong>
      </div>

      <div class="generator-privacy-note">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <circle cx="12" cy="12" r="9"/>
          <path d="M12 11v5M12 8h.01"/>
        </svg>
        <p>
          Генератор не сохраняет результат в SQLite или браузерном
          хранилище. Скопированный пароль попадёт в буфер обмена
          Windows — очищайте его после использования на общем устройстве.
        </p>
      </div>
    </aside>
  </div>
</section>
