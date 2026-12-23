<script lang="ts">
  type PasswordAutocomplete = "current-password" | "new-password";

  type Props = {
    id: string;
    name: string;
    label: string;
    placeholder?: string;
    autocomplete?: PasswordAutocomplete;
    required?: boolean;
    minLength?: number;
    class?: string;
    hint?: string;
  };

  let {
    id,
    name,
    label,
    placeholder = "Введите пароль",
    autocomplete = "current-password",
    required = false,
    minLength,
    class: className = "",
    hint = ""
  }: Props = $props();

  let visible = $state(false);
</script>

<div class={`ui-password-field ${className}`}>
  <label class="auth-input-label" for={id}>{label}</label>
  <div class="auth-input-wrap">
    <input
      {id}
      {name}
      type={visible ? "text" : "password"}
      {placeholder}
      {autocomplete}
      {required}
      minlength={minLength}
    />
    <button
      type="button"
      class="auth-visibility"
      aria-label={visible ? "Скрыть пароль" : "Показать пароль"}
      aria-pressed={visible}
      onclick={() => visible = !visible}
    >
      {#if visible}
        <svg viewBox="0 0 24 24">
          <path d="M3 3 21 21"/>
          <path d="M10.6 10.6a2 2 0 0 0 2.8 2.8"/>
          <path d="M9.9 5.2A11 11 0 0 1 12 5c5 0 8.5 3.5 10 7-.5 1.2-1.2 2.2-2 3.1M6.2 6.2C3.9 7.5 2.6 9.5 2 12c1.5 3.5 5 7 10 7 1.3 0 2.5-.3 3.6-.7"/>
        </svg>
      {:else}
        <svg viewBox="0 0 24 24">
          <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7Z"/>
          <circle cx="12" cy="12" r="3"/>
        </svg>
      {/if}
    </button>
  </div>
  {#if hint}
    <small class="ui-password-hint">{hint}</small>
  {/if}
</div>

<style>
  .ui-password-field { display: flex; flex-direction: column; gap: 0; }
  .ui-password-hint { margin-top: 6px; color: var(--vx-text-muted); font-size: 9px; }
</style>