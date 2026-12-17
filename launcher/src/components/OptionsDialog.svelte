<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { app, loadInstances } from '../lib/stores.svelte';
  import type { AppError, Instance, Options } from '../lib/types';

  let element: HTMLDialogElement;
  let instance = $state<Instance | null>(null);
  let options = $state<Options | null>(null);
  // Text areas hold one entry per line.
  let jvm = $state('');
  let game = $state('');
  let env = $state('');
  let custom = $state('');
  let error = $state('');
  let modAvailable = $state(false);
  const canUseMod = $derived(['fabric', 'quilt'].includes(instance?.loader.type ?? ''));

  const lines = (text: string) =>
    text
      .split('\n')
      .map((line) => line.trim())
      .filter(Boolean);

  export function show(target: Instance) {
    instance = target;
    options = structuredClone($state.snapshot(target.options));
    jvm = options.jvm_args.join('\n');
    game = options.game_args.join('\n');
    env = Object.entries(options.env)
      .map(([key, value]) => `${key}=${value}`)
      .join('\n');
    custom = options.command_override?.join('\n') ?? '';
    error = '';
    modAvailable = false;
    api.clientModAvailable(target.mc_version).then((available) => (modAvailable = available));
    element.showModal();
  }

  async function chooseJava() {
    const path = await open({});
    if (path && options) options.java_path = path;
  }

  async function generate() {
    error = '';
    try {
      if (instance) custom = (await api.previewCommand(instance.id)).join('\n');
    } catch (failure) {
      error = (failure as AppError).message;
    }
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (!instance || !options) return;
    const pairs = lines(env)
      .filter((line) => line.includes('='))
      .map((line) => [line.slice(0, line.indexOf('=')), line.slice(line.indexOf('=') + 1)]);
    try {
      await api.setOptions(instance.id, {
        ...$state.snapshot(options),
        // An empty number field means "use the default".
        min_mem_mb: options.min_mem_mb || null,
        max_mem_mb: options.max_mem_mb || null,
        width: options.width || null,
        height: options.height || null,
        wrapper: options.wrapper?.trim() || null,
        jvm_args: lines(jvm),
        game_args: lines(game),
        env: Object.fromEntries(pairs),
        command_override: custom.trim() ? lines(custom) : null,
      });
      await loadInstances();
      element.close();
    } catch (failure) {
      error = (failure as AppError).message;
    }
  }
</script>

<dialog
  bind:this={element}
  class="card m-auto max-h-[90vh] w-[36rem] overflow-auto text-(--text) backdrop:bg-black/60"
  aria-label={t('options.title')}
>
  {#if options}
    <form class="flex flex-col gap-3" onsubmit={save}>
      <h2 class="text-lg font-bold">{t('options.title')}: {instance?.name}</h2>

      <div class="grid grid-cols-2 gap-3">
        <label class="flex flex-col gap-1">
          {t('settings.minMemory')}
          <input
            class="field"
            type="number"
            min="256"
            bind:value={options.min_mem_mb}
            placeholder={String(app.settings?.default_min_mem_mb)}
          />
        </label>
        <label class="flex flex-col gap-1">
          {t('settings.maxMemory')}
          <input
            class="field"
            type="number"
            min="256"
            bind:value={options.max_mem_mb}
            placeholder={String(app.settings?.default_max_mem_mb)}
          />
        </label>
        <label class="flex flex-col gap-1">
          {t('options.width')}
          <input class="field" type="number" min="1" bind:value={options.width} placeholder="854" />
        </label>
        <label class="flex flex-col gap-1">
          {t('options.height')}
          <input
            class="field"
            type="number"
            min="1"
            bind:value={options.height}
            placeholder="480"
          />
        </label>
      </div>
      <label>
        <input type="checkbox" bind:checked={options.fullscreen} />
        {t('options.fullscreen')}
      </label>
      {#if canUseMod}
        <label>
          <input type="checkbox" bind:checked={options.client_mod} disabled={!modAvailable} />
          {t('options.clientMod')}
        </label>
        {#if !modAvailable}
          <p class="text-sm text-(--muted)">
            {t('options.clientModMissing', { version: instance?.mc_version ?? '' })}
          </p>
        {/if}
      {/if}

      <div class="flex items-center gap-2">
        <span class="min-w-0 flex-1 truncate">
          Java: {options.java_path ?? t('options.automatic')}
        </span>
        <button class="button" type="button" onclick={chooseJava}>{t('settings.choose')}</button>
        <button class="button" type="button" onclick={() => (options!.java_path = null)}>
          {t('settings.reset')}
        </button>
      </div>

      <label class="flex flex-col gap-1">
        {t('options.jvmArgs')}
        <textarea class="field font-mono text-xs" rows="3" bind:value={jvm}></textarea>
      </label>
      <label class="flex flex-col gap-1">
        {t('options.gameArgs')}
        <textarea class="field font-mono text-xs" rows="2" bind:value={game}></textarea>
      </label>
      <label class="flex flex-col gap-1">
        {t('options.env')}
        <textarea class="field font-mono text-xs" rows="2" bind:value={env} placeholder="NAME=value"
        ></textarea>
      </label>
      <label class="flex flex-col gap-1">
        {t('options.wrapper')}
        <input class="field" bind:value={options.wrapper} />
      </label>

      <label class="flex flex-col gap-1">
        {t('options.command')}
        <textarea class="field font-mono text-xs" rows="8" bind:value={custom} wrap="off"
        ></textarea>
      </label>
      <p class="text-sm text-(--muted)">{t('options.commandHint')}</p>
      <div class="flex gap-2">
        <button class="button" type="button" onclick={generate}>{t('options.generate')}</button>
        <button class="button" type="button" onclick={() => (custom = '')}>
          {t('settings.reset')}
        </button>
      </div>

      {#if error}<p class="text-red-500" role="alert">{error}</p>{/if}
      <div class="flex justify-end gap-2">
        <button class="button" type="button" onclick={() => element.close()}>
          {t('dialog.cancel')}
        </button>
        <button class="button" type="submit">{t('dialog.save')}</button>
      </div>
    </form>
  {/if}
</dialog>
