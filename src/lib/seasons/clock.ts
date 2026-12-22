// "Now", for everything about seasons. In the browser preview you can travel in time:
// http://localhost:1420/?now=2026-12-24T22:00
const travel = import.meta.env.DEV ? new URLSearchParams(location.search).get("now") : null;
const offset = travel ? new Date(travel).getTime() - Date.now() : 0;

export const today = () => new Date(Date.now() + offset);
