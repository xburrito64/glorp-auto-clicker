<script lang="ts">
  import Card from "$lib/components/Card.svelte";
  import HotkeyInput from "$lib/components/HotkeyInput.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import Toggle from "$lib/components/Toggle.svelte";
  import { themes, themeVars, type Theme } from "$lib/themes";
  import { SPECIAL_DAYS, daysUntil, nextDates, nextSeason, type SpecialDay } from "$lib/seasons/calendar";
  import type { Phase } from "$lib/seasons/sky";
  import { prettyHotkey } from "$lib/hotkeys";
  import type { Settings } from "$lib/types";

  let {
    settings = $bindable(),
    theme,
    phase,
    calendar,
    lat,
    wearing,
    tryingOn,
    ontry,
    onhotkey,
    recordingHotkey = $bindable(),
    listening,
    version,
    update,
    canUpdate,
    onlook,
    onupdate,
    onquit,
  }: {
    settings: Settings;
    /** What he has on right now. */
    theme: Theme;
    phase: Phase;
    calendar: Date;
    lat: number;
    wearing: SpecialDay | null;
    tryingOn: SpecialDay | null;
    ontry: (day: SpecialDay | null) => void;
    onhotkey: (accel: string) => Promise<string | null>;
    recordingHotkey: boolean;
    /** The shortcut that works right now, if any. */
    listening: string | null;
    version: string;
    /** The newer version that's waiting. */
    update: string | null;
    canUpdate: boolean;
    onlook: () => Promise<"new" | "newest" | "failed">;
    onupdate: () => void;
    onquit: () => void;
  } = $props();

  const varsStyle = (vars: Record<string, string>) =>
    Object.entries(vars)
      .map(([k, v]) => `--${k}:${v}`)
      .join(";");

  let looked = $state<"looking" | "new" | "newest" | "failed" | null>(null);
  async function look() {
    looked = "looking";
    looked = await onlook();
  }
  const news = $derived(
    update
      ? `Version ${update} is here!`
      : looked === "looking"
        ? "Looking around…"
        : looked === "newest"
          ? "This is the newest one there is"
          : looked === "failed"
            ? "Couldn't look. No internet?"
            : "",
  );

  /** Picking a look yourself always wins over the seasons. */
  function pick(id: string) {
    if (id === theme.id) return;
    settings.followSeasons = false;
    settings.theme = id;
  }

  const upNext = $derived.by(() => {
    const { season, from } = nextSeason(calendar, lat);
    return `${season[0].toUpperCase()}${season.slice(1)} comes on ${from.toLocaleDateString("en", { month: "long", day: "numeric" })}`;
  });

  /** What comes next first. */
  const days = $derived([...SPECIAL_DAYS].sort((a, b) => +nextDates(a, calendar)[0] - +nextDates(b, calendar)[0]));

  function when(day: SpecialDay): string {
    const days = daysUntil(nextDates(day, calendar)[0], calendar);
    return days === 0 ? "now!" : days === 1 ? "tomorrow" : `in ${days} days`;
  }
</script>

<Card title="Start / stop hotkey" icon="keyboard" hint="Works anywhere, even while Glorp naps in the tray.">
  <HotkeyInput value={settings.hotkey} onchange={onhotkey} bind:recording={recordingHotkey} />
  {#if listening !== settings.hotkey && !recordingHotkey}
    <p class="taken">
      Another app is using {prettyHotkey(settings.hotkey)} right now.
      {listening ? `Until it's free again, use ${prettyHotkey(listening)}.` : "Pick another one, or only the buttons will work."}
    </p>
  {/if}
</Card>

<Card title="Theme" icon="palette">
  <div class="themes">
    {#each themes as t (t.id)}
      {@const Mascot = t.mascot}
      <button
        type="button"
        class="theme"
        class:on={theme.id === t.id}
        style={varsStyle(themeVars(t, phase))}
        onclick={() => pick(t.id)}
        title={t.blurb}
      >
        <span class="preview">
          <span class="mini"><Mascot mood="idle" cps={0} outfit={t.outfit} /></span>
        </span>
        <span class="tname">{t.name}</span>
      </button>
    {/each}
  </div>
  <div class="switch">
    <Toggle bind:checked={settings.followSeasons} label="Follow the seasons" hint={settings.followSeasons ? upNext : "Glorp changes with the time of year"} />
  </div>
</Card>

<Card title="Special days" icon="calendar">
  <div class="themes">
    {#each days as d (d.id)}
      {@const Mascot = theme.mascot}
      <button
        type="button"
        class="theme"
        class:on={wearing?.id === d.id}
        onclick={() => ontry(tryingOn?.id === d.id ? null : d)}
        title={tryingOn?.id === d.id ? "Take it off again" : "Try it on"}
      >
        <span class="preview tall">
          <span class="mini"><Mascot mood="idle" cps={0} outfit={{ ...theme.outfit, ...d.outfit }} /></span>
        </span>
        <span class="tname">{d.name}</span>
        <span class="when">{tryingOn?.id === d.id ? "trying it on" : when(d)}</span>
      </button>
    {/each}
  </div>
  <div class="switch">
    <Toggle bind:checked={settings.specialDays} label="Dress up on special days" hint="Tap one to try it on early" />
  </div>
</Card>

<Card title="Startup" icon="power">
  <Toggle bind:checked={settings.autostart} label="Start with Windows" hint="Glorp wakes up when your PC does" />
  <Toggle bind:checked={settings.startMinimized} label="Start hidden in tray" hint="Skip the window, just the tray icon" />
</Card>

<Card title="Updates" icon="repeat">
  <div class="version">
    <span class="now"><b>Glorp {version}</b>{#if news}<small class:fresh={!!update}>{news}</small>{/if}</span>
    {#if update}
      <button type="button" class="act" disabled={!canUpdate} onclick={onupdate}>Update me!</button>
    {:else}
      <button type="button" class="act quiet" disabled={looked === "looking"} onclick={look}>Look for a new one</button>
    {/if}
  </div>
  <Toggle bind:checked={settings.autoUpdate} label="Look for new versions" hint="Now and then, and he always asks before changing" />
</Card>

<div class="footer">
  <p><Icon name="tray" size={15} /> Closing the window tucks Glorp into your tray, down by the clock.</p>
  <button type="button" class="quit" onclick={onquit}>Quit Glorp for real</button>
</div>

<style>
  .themes {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }
  .theme {
    font: inherit;
    border: 2px solid var(--border);
    border-radius: 18px;
    padding: 6px 6px 8px;
    background: var(--surface);
    cursor: pointer;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    transition: transform 0.15s, border-color 0.2s, box-shadow 0.2s;
  }
  .theme:hover {
    transform: translateY(-2px);
  }
  .theme:active {
    transform: scale(0.95);
  }
  .theme.on {
    border-color: var(--primary);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--primary) 35%, transparent);
  }
  .preview {
    width: 100%;
    height: 64px;
    border-radius: 13px;
    background: linear-gradient(160deg, var(--hero-1), var(--hero-2));
    display: flex;
    align-items: flex-end;
    justify-content: center;
    overflow: hidden;
  }
  .mini {
    width: 58px;
    height: 58px;
  }
  /* The little ones hold still until you come close: three nonstop Glorps cost real CPU. */
  .theme:not(:hover):not(:focus-visible) .mini :global(*) {
    animation: none !important;
  }
  .tname {
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 12.5px;
    color: var(--text);
  }
  .preview.tall {
    height: 74px;
  }
  .when {
    margin-top: -5px;
    font-size: 11.5px;
    color: var(--text-soft);
  }
  .taken {
    margin: 10px 4px 0;
    font-size: 13px;
    line-height: 1.4;
    color: color-mix(in srgb, var(--stop) 60%, var(--text));
  }
  .version {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    min-height: 40px;
    margin: 0 4px 6px;
  }
  .now {
    display: flex;
    flex-direction: column;
    font-size: 14px;
    color: var(--text);
  }
  .now small {
    font-size: 12.5px;
    color: var(--text-soft);
  }
  .now .fresh {
    color: var(--primary-2);
    font-weight: 700;
  }
  .act {
    flex: none;
    font: inherit;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 13px;
    border: 0;
    border-radius: 999px;
    padding: 8px 15px;
    cursor: pointer;
    color: var(--primary-text);
    background: linear-gradient(180deg, var(--primary), var(--primary-2));
    transition: transform 0.12s, opacity 0.2s;
  }
  .act.quiet {
    color: var(--text);
    background: var(--surface-3);
  }
  .act:active {
    transform: scale(0.95);
  }
  .act:disabled {
    opacity: 0.55;
    cursor: default;
  }
  .switch {
    margin: 10px 4px 0;
  }
  .footer {
    text-align: center;
    padding: 4px 8px 8px;
  }
  .footer p {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    margin: 0 0 10px;
    font-size: 12.5px;
    color: var(--text-soft);
  }
  .quit {
    font: inherit;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 13px;
    color: var(--stop-2);
    background: transparent;
    border: 2px solid color-mix(in srgb, var(--stop) 45%, transparent);
    border-radius: 999px;
    padding: 6px 16px;
    cursor: pointer;
    transition: background 0.2s, transform 0.15s;
  }
  .quit:hover {
    background: color-mix(in srgb, var(--stop) 12%, transparent);
  }
  .quit:active {
    transform: scale(0.95);
  }
</style>
