<!-- Decorations for special days, hung over whatever theme is on. -->
<script lang="ts">
  import type { Component } from "svelte";
  import type { SpecialDay } from "$lib/seasons/calendar";
  import Birthday from "./days/Birthday.svelte";
  import Christmas from "./days/Christmas.svelte";
  import Easter from "./days/Easter.svelte";
  import Fools from "./days/Fools.svelte";
  import Halloween from "./days/Halloween.svelte";
  import NewYear from "./days/NewYear.svelte";
  import Patrick from "./days/Patrick.svelte";
  import UfoDay from "./days/UfoDay.svelte";
  import Valentine from "./days/Valentine.svelte";
  import type { DayProps } from "./types";

  let { day, ...props }: DayProps & { day: SpecialDay["id"] } = $props();

  const SCENES: Record<SpecialDay["id"], Component<DayProps>> = {
    christmas: Christmas,
    newyear: NewYear as Component<DayProps>,
    valentine: Valentine,
    patrick: Patrick,
    fools: Fools,
    easter: Easter,
    ufo: UfoDay,
    birthday: Birthday,
    halloween: Halloween,
  };
  const Scene = $derived(SCENES[day]);
</script>

<Scene {...props} />
