<!-- A number slider with its label and the current value. -->
<script lang="ts">
  let {
    value = $bindable(0),
    label,
    min = 0,
    max = 100,
    step = 1,
    onchange,
  }: {
    value?: number;
    label: string;
    min?: number;
    max?: number;
    step?: number;
    /** Runs when the user lets go. */
    onchange?: (value: number) => void;
  } = $props();
</script>

<label>
  <span class="head"><span>{label}</span><output>{value}</output></span>
  <input type="range" bind:value {min} {max} {step} onchange={() => onchange?.(value)} />
</label>

<style>
  label {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .head {
    display: flex;
    justify-content: space-between;
  }

  output {
    color: var(--muted);
  }

  input {
    width: 100%;
    accent-color: var(--accent);
    cursor: pointer;
  }
</style>
