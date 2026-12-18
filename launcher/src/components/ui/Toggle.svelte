<!-- An on/off switch with its label. -->
<script lang="ts">
  let {
    checked = $bindable(false),
    label,
    hideLabel = false,
    disabled = false,
    onchange,
  }: {
    checked?: boolean;
    label: string;
    /** Shows only the switch; the label is still read aloud. */
    hideLabel?: boolean;
    disabled?: boolean;
    onchange?: (checked: boolean) => void;
  } = $props();
</script>

<label class={{ disabled }}>
  <span class={{ 'sr-only': hideLabel }}>{label}</span>
  <input
    type="checkbox"
    role="switch"
    bind:checked
    {disabled}
    onchange={() => onchange?.(checked)}
  />
</label>

<style>
  label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    cursor: pointer;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .disabled {
    opacity: 0.55;
    cursor: default;
  }

  input {
    appearance: none;
    flex-shrink: 0;
    width: 40px;
    height: 22px;
    border: 1px solid var(--border-2);
    border-radius: 11px;
    background: var(--glass);
    cursor: inherit;
    transition: background-color 0.15s var(--ease);
  }

  input::before {
    content: '';
    display: block;
    width: 14px;
    height: 14px;
    margin: 3px;
    border-radius: 50%;
    background: var(--muted);
    transition: transform 0.15s var(--ease);
  }

  input:checked {
    background: var(--accent);
    border-color: var(--accent);
  }

  input:checked::before {
    background: var(--accent-text);
    transform: translateX(18px);
  }
</style>
