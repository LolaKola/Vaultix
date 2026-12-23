<script lang="ts">
  type InputAutocomplete =
    | "on"
    | "off"
    | "name"
    | "username"
    | "email"
    | "url"
    | "new-password"
    | "current-password"
    | "organization"
    | "street-address";

  type Props = {
    id?: string;
    label: string;
    value?: string;
    type?: "text" | "email" | "url" | "search" | "password";
    placeholder?: string;
    name?: string;
    autocomplete?: InputAutocomplete;
    required?: boolean;
    disabled?: boolean;
    maxLength?: number;
    class?: string;
    error?: string;
  };

  let {
    id: providedId,
    label,
    value = $bindable(""),
    type = "text",
    placeholder = "",
    name,
    autocomplete,
    required = false,
    disabled = false,
    maxLength,
    class: className = "",
    error = ""
  }: Props = $props();

  // Идентификатор можно задать извне; резервный вариант строится из подписи поля.
  const inputId = $derived(
    providedId ?? `ui-input-${label.toLowerCase().replaceAll(" ", "-")}`
  );
</script>

<label class={`ui-input-field ${className}`} for={inputId}>
  <span>{label}</span>
  <input
    id={inputId}
    {type}
    {name}
    {autocomplete}
    {placeholder}
    {required}
    {disabled}
    maxlength={maxLength}
    bind:value
    aria-invalid={error.length > 0}
  />
  {#if error}
    <small class="ui-input-error">{error}</small>
  {/if}
</label>

<style>
  .ui-input-field {
    display: flex; flex-direction: column; gap: 8px; color: var(--vx-text-secondary);
    font-size: 10px; font-weight: 600;
  }
  .ui-input-field input {
    width: 100%; min-width: 0; height: 39px; padding: 0 11px; color: var(--vx-text);
    background: #121720; border: 1px solid var(--vx-border-strong); border-radius: 8px;
    outline: none; font: inherit; font-size: 11px; font-weight: 400;
    transition: border-color 150ms ease, box-shadow 150ms ease;
  }
  .ui-input-field input:focus { border-color: var(--vx-accent); box-shadow: 0 0 0 3px rgba(87,152,255,.09); }
  .ui-input-field input:disabled { opacity: .55; cursor: not-allowed; }
  .ui-input-field input::placeholder { color: var(--vx-text-muted); }
  .ui-input-field input[aria-invalid="true"] { border-color: var(--vx-danger); }
  .ui-input-error { color: var(--vx-danger); font-size: 9px; font-weight: 450; }
</style>