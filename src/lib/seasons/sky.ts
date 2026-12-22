// Is it light or dark outside? Worked out from the sun's real position, so it gets dark early
// in winter and late in summer. The place is guessed from the PC's time zone: no internet and
// no location permission needed, and close enough to be right within a few minutes.

export type Phase = "day" | "glow" | "night"; // glow = sunrise and sunset

export interface Place {
  lat: number;
  lon: number;
}

/** City (last part of the time zone's name), latitude, longitude. */
const CITIES = `
Zurich 47 9|Berlin 52 13|Busingen 48 9|Vienna 48 16|Vaduz 47 10|Paris 49 2|Brussels 51 4|Amsterdam 52 5|Luxembourg 50 6
London 52 0|Dublin 53 -6|Lisbon 39 -9|Madeira 33 -17|Azores 38 -26|Madrid 40 -4|Canary 28 -15|Ceuta 36 -5|Gibraltar 36 -5|Andorra 43 2|Monaco 44 7
Rome 42 12|Vatican 42 12|San_Marino 44 12|Malta 36 15|Prague 50 14|Bratislava 48 17|Budapest 48 19|Warsaw 52 21|Ljubljana 46 15|Zagreb 46 16
Sarajevo 44 18|Belgrade 45 20|Podgorica 42 19|Skopje 42 21|Tirane 41 20|Athens 38 24|Sofia 43 23|Bucharest 44 26|Chisinau 47 29|Istanbul 41 29
Kiev 50 31|Kyiv 50 31|Minsk 54 28|Vilnius 55 25|Riga 57 24|Tallinn 59 25|Helsinki 60 25|Mariehamn 60 20|Stockholm 59 18|Oslo 60 11|Copenhagen 56 13
Reykjavik 64 -22|Faroe 62 -7|Longyearbyen 78 16|Moscow 56 38|Kaliningrad 55 21|Samara 53 50|Volgograd 49 44|Simferopol 45 34
Yekaterinburg 57 61|Omsk 55 73|Novosibirsk 55 83|Krasnoyarsk 56 93|Irkutsk 52 104|Yakutsk 62 130|Vladivostok 43 132|Magadan 60 151|Kamchatka 53 159
New_York 41 -74|Detroit 42 -83|Toronto 44 -79|Montreal 45 -74|Halifax 45 -64|St_Johns 48 -53|Chicago 42 -88|Winnipeg 50 -97|Denver 40 -105|Boise 44 -116
Edmonton 54 -113|Regina 50 -105|Phoenix 33 -112|Los_Angeles 34 -118|Vancouver 49 -123|Anchorage 61 -150|Honolulu 21 -158|Whitehorse 61 -135|Yellowknife 62 -114
Mexico_City 19 -99|Monterrey 26 -100|Cancun 21 -87|Tijuana 33 -117|Guatemala 15 -91|Costa_Rica 10 -84|Panama 9 -80|Havana 23 -82|Jamaica 18 -77
Puerto_Rico 18 -66|Santo_Domingo 18 -70|Bogota 5 -74|Caracas 10 -67|Lima -12 -77|Guayaquil -2 -80|La_Paz -17 -68|Asuncion -25 -58|Santiago -33 -71
Buenos_Aires -35 -58|Cordoba -31 -64|Montevideo -35 -56|Sao_Paulo -24 -47|Bahia -13 -39|Recife -8 -35|Fortaleza -4 -39|Manaus -3 -60|Nuuk 64 -52|Godthab 64 -52
Tokyo 36 140|Seoul 38 127|Pyongyang 39 126|Shanghai 31 121|Urumqi 44 88|Hong_Kong 22 114|Macau 22 114|Taipei 25 122|Manila 15 121|Ulaanbaatar 48 107
Saigon 11 107|Ho_Chi_Minh 11 107|Bangkok 14 101|Singapore 1 104|Kuala_Lumpur 3 102|Jakarta -6 107|Makassar -5 119|Calcutta 23 88|Kolkata 23 88|Dhaka 24 90
Katmandu 28 85|Kathmandu 28 85|Colombo 7 80|Karachi 25 67|Kabul 35 69|Tashkent 41 69|Almaty 43 77|Tehran 36 51|Baghdad 33 44|Dubai 25 55|Riyadh 25 47
Kuwait 29 48|Qatar 25 52|Jerusalem 32 35|Beirut 34 36|Amman 32 36|Damascus 34 36|Nicosia 35 33|Baku 40 50|Tbilisi 42 45|Yerevan 40 45
Cairo 30 31|Tripoli 33 13|Tunis 37 10|Algiers 37 3|Casablanca 34 -8|Dakar 15 -17|Lagos 6 3|Accra 6 0|Addis_Ababa 9 39|Nairobi -1 37|Kampala 0 33
Johannesburg -26 28|Harare -18 31|Maputo -26 33|Windhoek -23 17|Luanda -9 13|Lusaka -15 28|Antananarivo -19 48|Mauritius -20 58|Reunion -21 56
Sydney -34 151|Melbourne -38 145|Hobart -43 147|Brisbane -27 153|Adelaide -35 139|Darwin -12 131|Perth -32 116|Auckland -37 175|Chatham -44 -177|Fiji -18 178
`;

/** For time zones not in the list: a typical latitude for that part of the world. */
const REGIONS: Record<string, number> = {
  Europe: 48, America: 38, Asia: 32, Africa: 5, Australia: -33, Pacific: -14, Atlantic: 35, Indian: -10, Antarctica: -75, Arctic: 78,
};

export function placeFor(zone: string, standardOffsetMin: number): Place {
  const city = zone.split("/").pop() ?? "";
  for (const entry of CITIES.trim().split(/[|\n]/)) {
    const [name, lat, lon] = entry.split(" ");
    if (name === city) return { lat: +lat, lon: +lon };
  }
  return { lat: REGIONS[zone.split("/")[0]] ?? 45, lon: -standardOffsetMin / 4 };
}

/** Where this PC is, more or less. */
export function here(): Place {
  const travel = import.meta.env.DEV ? new URLSearchParams(location.search).get("zone") : null;
  const zone = travel ?? Intl.DateTimeFormat().resolvedOptions().timeZone ?? "";
  const y = new Date().getFullYear();
  const standard = Math.max(new Date(y, 0, 1).getTimezoneOffset(), new Date(y, 6, 1).getTimezoneOffset());
  return placeFor(zone, standard);
}

/** Height of the sun above the horizon, in degrees (good to a fraction of a degree). */
export function sunHeight(at: Date, { lat, lon }: Place): number {
  const rad = Math.PI / 180;
  const d = at.getTime() / 86_400_000 - 10_957.5; // days since noon on 1 January 2000
  const g = (357.529 + 0.98560028 * d) * rad;
  const l = (280.459 + 0.98564736 * d + 1.915 * Math.sin(g) + 0.02 * Math.sin(2 * g)) * rad;
  const tilt = 23.439 * rad;
  const ra = Math.atan2(Math.cos(tilt) * Math.sin(l), Math.cos(l));
  const dec = Math.asin(Math.sin(tilt) * Math.sin(l));
  const sidereal = ((18.697374558 + 24.06570982441908 * d) * 15 + lon) * rad;
  const h = Math.sin(lat * rad) * Math.sin(dec) + Math.cos(lat * rad) * Math.cos(dec) * Math.cos(sidereal - ra);
  return Math.asin(h) / rad;
}

export function phaseAt(at: Date, place: Place): Phase {
  const h = sunHeight(at, place);
  return h > 4 ? "day" : h > -6 ? "glow" : "night";
}
