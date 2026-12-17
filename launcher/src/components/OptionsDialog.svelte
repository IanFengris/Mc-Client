<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { app, loadInstances } from '../lib/stores.svelte';
  import type { AppError, Instance, Options } from '../lib/types';
  import Button from './ui/Button.svelte';
  import Modal from './ui/Modal.svelte';
  import TextField from './ui/TextField.svelte';
  import Toggle from './ui/Toggle.svelte';

  const FORM_ID = 'options-form';

  let visible = $state(false);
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
    visible = true;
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
      visible = false;
    } catch (failure) {
      error = (failure as AppError).message;
    }
  }
</script>

<Modal bind:open={visible} title="{t('options.title')}: {instance?.name ?? ''}">
  {#if options}
    <form id={FORM_ID} class="flex flex-col gap-3" onsubmit={save}>
      <div class="grid grid-cols-2 gap-3">
        <TextField
          label={t('settings.minMemory')}
          type="number"
          min="256"
          bind:value={options.min_mem_mb}
          placeholder={String(app.settings?.default_min_mem_mb)}
        />
        <TextField
          label={t('settings.maxMemory')}
          type="number"
          min="256"
          bind:value={options.max_mem_mb}
          placeholder={String(app.settings?.default_max_mem_mb)}
        />
        <TextField
          label={t('options.width')}
          type="number"
          min="1"
          bind:value={options.width}
          placeholder="854"
        />
        <TextField
          label={t('options.height')}
          type="number"
          min="1"
          bind:value={options.height}
          placeholder="480"
        />
      </div>
      <Toggle label={t('options.fullscreen')} bind:checked={options.fullscreen} />
      {#if canUseMod}
        <Toggle
          label={t('options.clientMod')}
          bind:checked={options.client_mod}
          disabled={!modAvailable}
        />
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
        <Button onclick={chooseJava}>{t('settings.choose')}</Button>
        <Button onclick={() => (options!.java_path = null)}>{t('settings.reset')}</Button>
      </div>

      <TextField label={t('options.jvmArgs')} rows={3} bind:value={jvm} />
      <TextField label={t('options.gameArgs')} rows={2} bind:value={game} />
      <TextField label={t('options.env')} rows={2} bind:value={env} placeholder="NAME=value" />
      <TextField label={t('options.wrapper')} bind:value={options.wrapper} />
      <TextField label={t('options.command')} rows={8} wrap="off" bind:value={custom} />
      <p class="text-sm text-(--muted)">{t('options.commandHint')}</p>
      <div class="flex gap-2">
        <Button onclick={generate}>{t('options.generate')}</Button>
        <Button onclick={() => (custom = '')}>{t('settings.reset')}</Button>
      </div>

      {#if error}<p class="text-(--danger)" role="alert">{error}</p>{/if}
    </form>
  {/if}
  {#snippet actions()}
    <Button onclick={() => (visible = false)}>{t('dialog.abort')}</Button>
    <Button variant="primary" type="submit" form={FORM_ID}>{t('dialog.save')}</Button>
  {/snippet}
</Modal>
