<!-- One of the paws Glorp holds on with: the paw itself over the edge, and the arm he lifts to wave. -->
<script lang="ts">
  export type Hold = "rest" | "up" | "wave" | "tap" | "tips" | "gone";
  let { side, hold, part }: { side: "l" | "r"; hold: Hold; part: "paw" | "arm" } = $props();
</script>

{#if part === "paw"}
  <span class="paw {side} {hold}">
    <svg viewBox="0 0 34 30" aria-hidden="true">
      <path class="skin" d="M4 14 C4 5 10 2 17 2 C24 2 30 5 30 14 C31 22 28 27 24 27 C21 27 20 25.5 20 25.5 Q17 29 14 25.5 C14 25.5 13 27 10 27 C6 27 3 22 4 14 Z" />
      <path class="toes" d="M13.5 25 V19.5 M20.5 25 V19.5" />
      <path class="gloss" d="M10 9 Q12.5 6 16.5 6" />
    </svg>
  </span>
{:else}
  <span class="arm {side} {hold}">
    <svg viewBox="0 0 34 110" aria-hidden="true">
      <path class="skin" d="M7 108 L7 72 C8 54 4 40 4 17 C4 6 10 2 17 2 C24 2 30 6 30 17 C30 40 26 54 27 72 L27 108 Z" />
      <path class="toes" d="M12.5 4.5 V11 M21.5 4.5 V11" />
      <ellipse class="pad" cx="17" cy="20" rx="6" ry="5" />
      <circle class="pad" cx="10.5" cy="12.6" r="2.1" /><circle class="pad" cx="17" cy="10.6" r="2.1" /><circle class="pad" cx="23.5" cy="12.6" r="2.1" />
    </svg>
  </span>
{/if}

<style>
  .paw,
  .arm {
    position: absolute;
    pointer-events: none;
    transition: transform 0.22s cubic-bezier(0.3, 1.5, 0.5, 1);
  }
  svg {
    display: block;
    width: 100%;
    overflow: visible;
  }
  .paw {
    top: -9px;
    width: 27px;
    transform-origin: 50% 40%;
  }
  .paw.l { left: 72px; --lean: -7deg; }
  .paw.r { right: 72px; --lean: 7deg; }
  .paw { transform: rotate(var(--lean)); }
  .paw.up, .paw.wave { transform: translateY(-16px) rotate(var(--lean)) scale(0.5); opacity: 0; transition-duration: 0.12s; }
  /* Only his fingertips are left. */
  .paw.tips { transform: translateY(-3px) rotate(var(--lean)) scale(0.94, 0.72); transition: transform 1.2s ease-in-out; }
  .paw.gone { transform: translateY(-26px) scale(0.6, 0.3); opacity: 0; transition: transform 0.16s ease-in, opacity 0.06s linear 0.1s; }
  .paw.tap svg { animation: tap 0.62s ease-in-out infinite; transform-origin: 50% 90%; }
  .paw.tap.r svg { animation-delay: -0.31s; }

  .arm {
    /* Reaches well below the edge, or its end would show when he bounces it. */
    bottom: -32px;
    width: 27px;
    transform-origin: 50% 59px;
    transform: translateY(74px);
    transition: transform 0.16s ease-in;
  }
  .arm.l { left: 56px; }
  .arm.r { right: 56px; }
  .arm.up, .arm.wave { transform: translateY(0) rotate(10deg); transition: transform 0.26s cubic-bezier(0.3, 1.6, 0.5, 1) 0.05s; }
  .arm.l.up, .arm.l.wave { transform: translateY(0) rotate(-10deg); }
  .arm svg { transform-origin: 50% 53px; }
  .arm.wave svg { animation: wave 0.5s ease-in-out infinite; }
  .arm.up svg { animation: eager 0.42s ease-in-out infinite; }

  .skin {
    fill: var(--glorp-mid);
    stroke: var(--glorp-outline);
    stroke-width: 3;
    stroke-linejoin: round;
  }
  .toes {
    fill: none;
    stroke: var(--glorp-outline);
    stroke-width: 2.4;
    stroke-linecap: round;
  }
  .gloss {
    fill: none;
    stroke: var(--glorp-light);
    stroke-width: 3.4;
    stroke-linecap: round;
  }
  .pad {
    fill: var(--glorp-blush);
  }
  @keyframes tap {
    0%, 55%, 100% { transform: rotate(0) translateY(0); }
    25% { transform: rotate(-9deg) translateY(-6px); }
  }
  @keyframes wave {
    0%, 100% { transform: rotate(-13deg); }
    50% { transform: rotate(15deg); }
  }
  @keyframes eager {
    0%, 100% { transform: translateY(0); }
    50% { transform: translateY(-5px); }
  }
</style>
