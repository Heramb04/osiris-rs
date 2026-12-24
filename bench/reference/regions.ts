export function getRegionsForBounds(lat: number, lng: number, radius: number): string[] {
  const regions: string[] = [];
  // UK
  if (lat > 49 && lat < 61 && lng > -8 && lng < 2) regions.push('uk');
  // US-East
  if (lat > 24 && lat < 49 && lng > -85 && lng < -66) regions.push('us-east');
  // US-West
  if (lat > 24 && lat < 49 && lng > -125 && lng < -100) regions.push('us-west');
  // Utah (UDOT) — explicit, since us-west only covers WA + CA
  if (lat > 36.9 && lat < 42.1 && lng > -114.2 && lng < -108.9) regions.push('utah');
  // Oregon (ODOT) — explicit, since us-west only covers WA + CA
  if (lat > 41.9 && lat < 46.3 && lng > -124.6 && lng < -116.4) regions.push('oregon');
  // Nevada (NDOT) — explicit, since us-west only covers WA + CA
  if (lat > 34.9 && lat < 42.1 && lng > -120.1 && lng < -113.9) regions.push('nevada');
  // Idaho (ITD 511) — explicit, since us-west only covers WA + CA
  if (lat > 41.9 && lat < 49.1 && lng > -117.3 && lng < -111.0) regions.push('idaho');
  // Texas (TxDOT), including El Paso west of the central region.
  if (lat > 25.8 && lat < 36.6 && lng > -106.7 && lng < -93.4) regions.push('texas');
  // US-Central
  if (lat > 24 && lat < 49 && lng > -105 && lng < -80) regions.push('us-central');
  // Michigan (MDOT) — explicit, since us-central only covers Illinois
  if (lat > 41.6 && lat < 48.3 && lng > -90.5 && lng < -82.1) regions.push('michigan');
  // Indiana (INDOT TrafficWise) — explicit, since us-central only covers Illinois
  if (lat > 37.7 && lat < 41.9 && lng > -88.2 && lng < -84.6) regions.push('indiana');
  // Iowa (Iowa DOT 511) — explicit, since us-central only covers Illinois
  if (lat > 40.3 && lat < 43.6 && lng > -96.7 && lng < -90.1) regions.push('iowa');
  // Louisiana (LADOTD 511) — explicit, since neither us-central nor us-east reaches the Gulf coast
  if (lat > 28.8 && lat < 33.1 && lng > -94.2 && lng < -88.6) regions.push('louisiana');
  /* The rest of the southern tier, all on the same IBI 511 stack. Each is
     listed explicitly for the same reason Louisiana is: the broad us-east and
     us-central boxes cover the latitudes but carry none of these agencies. */
  if (lat > 24.4 && lat < 31.1 && lng > -87.7 && lng < -79.9) regions.push('florida');
  if (lat > 30.3 && lat < 35.1 && lng > -85.7 && lng < -80.8) regions.push('georgia');
  // South Carolina (SCDOT 511) — an Iteris build rather than IBI, but listed here with its neighbours
  if (lat > 31.9 && lat < 35.3 && lng > -83.5 && lng < -78.4) regions.push('southcarolina');
  if (lat > 33.8 && lat < 36.6 && lng > -84.4 && lng < -75.4) regions.push('northcarolina');
  // Delaware (DelDOT) — explicit, since us-east covers the latitudes but carries none of its cameras
  if (lat > 38.4 && lat < 39.9 && lng > -75.85 && lng < -74.95) regions.push('delaware');
  // Virginia (VDOT 511) — explicit for the same reason as Delaware
  if (lat > 36.4 && lat < 39.6 && lng > -83.8 && lng < -75.1) regions.push('virginia');
  if (lat > 31.3 && lat < 37.1 && lng > -115.0 && lng < -109.0) regions.push('arizona');
  // Maryland (MDOT SHA CHART) — explicit, since us-east covers the latitudes but carries none of its cameras
  if (lat > 37.85 && lat < 39.8 && lng > -79.55 && lng < -74.95) regions.push('maryland');
  // Canada
  if (lat > 42 && lat < 70 && lng > -141 && lng < -52) regions.push('canada', 'canada-511');
  // Alaska (DOT&PF 511)
  if (lat > 51 && lat < 71.6 && lng > -170 && lng < -129.9) regions.push('alaska');
  if (lat > 53.3 && lat < 53.8 && lng > -114.0 && lng < -113.2) regions.push('edmonton');
  if (lat > 50.8 && lat < 51.3 && lng > -114.4 && lng < -113.8) regions.push('calgary');
  if (lat > 43.4 && lat < 49.5 && lng > -97.3 && lng < -89.4) regions.push('minnesota');
  if (lat > 36.9 && lat < 41.1 && lng > -109.1 && lng < -102.0) regions.push('colorado');
  if (lat > 39.9 && lat < 43.1 && lng > -104.1 && lng < -95.3) regions.push('nebraska');
  if (lat > 36.9 && lat < 40.1 && lng > -102.1 && lng < -94.5) regions.push('kansas');
  if (lat > 42.6 && lat < 47.5 && lng > -73.5 && lng < -66.8) regions.push('new-england');
  if (lat > 40.4 && lat < 45.1 && lng > -79.8 && lng < -71.8) regions.push('new-york');
  if (lat > 38.85 && lat < 41.4 && lng > -75.6 && lng < -73.85) regions.push('new-jersey');
  if (lat > 39.7 && lat < 42.3 && lng > -80.6 && lng < -74.6) regions.push('pennsylvania');
  if (lat > 40.9 && lat < 42.1 && lng > -73.8 && lng < -71.7) regions.push('connecticut');
  if (lat > 35.9 && lat < 40.7 && lng > -95.8 && lng < -89.0) regions.push('missouri');
  if (lat > 29.9 && lat < 30.8 && lng > -98.2 && lng < -97.3) regions.push('austin');
  if (lat > 30.1 && lat < 35.1 && lng > -88.6 && lng < -84.8) regions.push('alabama');
  if (lat > 42.4 && lat < 46.0 && lng > -104.1 && lng < -96.4) regions.push('south-dakota');
  if (lat > 44.3 && lat < 49.1 && lng > -116.1 && lng < -104.0) regions.push('montana');
  if (lat > 37.85 && lat < 38.25 && lng > -84.7 && lng < -84.25) regions.push('lexington');
  if (lat > 30.0 && lat < 35.1 && lng > -91.7 && lng < -88.0) regions.push('mississippi');
  if (lat > 37.1 && lat < 40.7 && lng > -82.7 && lng < -77.6) regions.push('west-virginia');
  if (lat > 43.7 && lat < 44.45 && lng > -79.9 && lng < -79.05) regions.push('york-region');
  if (lat > 42.4 && lat < 47.4 && lng > -93.0 && lng < -86.2) regions.push('wisconsin');
  if (lat > 38.2 && lat < 42.4 && lng > -85.0 && lng < -80.3) regions.push('ohio');
  if (lat > 31.3 && lat < 37.05 && lng > -109.1 && lng < -103.0) regions.push('new-mexico');
  if (lat > 38.8 && lat < 38.95 && lng > -77.2 && lng < -77.0) regions.push('arlington');
  if (lat > 47.45 && lat < 47.8 && lng > -122.5 && lng < -122.2) regions.push('seattle');
  if (lat > 47.05 && lat < 47.85 && lng > -122.6 && lng < -121.0) regions.push('king-county');
  if (lat > 45.8 && lat < 49.1 && lng > -104.2 && lng < -96.4) regions.push('north-dakota');
  if (lat > 38.85 && lat < 39.1 && lng > -95.45 && lng < -95.1) regions.push('lawrence');
  if (lat > 31.95 && lat < 33.0 && lng > -81.4 && lng < -80.3) regions.push('beaufort');
  // USGS river cameras: the states, Alaska, Hawaii and Puerto Rico, and Guam
  if (lat > 13 && lat < 72 && (lng < -60 || (lng > 144 && lng < 146))) regions.push('usgs-rivers');
  // USGS volcano cameras: the Aleutians (across the date line), Alaska, the Cascades, Yellowstone and Hawaii
  if (lat > 18 && lat < 72 && (lng < -109 || lng > 170)) regions.push('usgs-volcanoes');
  // Europe
  const inBulgaria = lat > 41 && lat < 44.5 && lng > 22 && lng < 29.5;
  const inGreece = lat > 34.5 && lat < 41.8 && lng > 19 && lng < 30;
  const inSerbia = lat > 42 && lat < 46.5 && lng > 18.8 && lng < 23.3;
  const inMacedonia = lat > 40.8 && lat < 42.8 && lng > 20.4 && lng < 23.2;
  const inRomania = lat > 43.5 && lat < 48.5 && lng > 20 && lng < 29.8;
  const inTurkey = lat > 35.5 && lat < 42.5 && lng > 25.5 && lng < 45;
  const inItaly = lat > 36 && lat < 47.5 && lng > 6.5 && lng < 18.5;
  const inCzechia = lat > 48.5 && lat < 51.1 && lng > 12 && lng < 18.9;
  const inSlovakia = lat > 47.7 && lat < 49.6 && lng > 16.8 && lng < 22.6;
  const inGermany = lat > 47 && lat < 55.1 && lng > 5.8 && lng < 15.1;
  const inFrance = lat > 42.3 && lat < 51.1 && lng > -5 && lng < 8.3;
  const inSpain = lat > 27 && lat < 43.8 && lng > -18.2 && lng < 4.4;
  const inPoland = lat > 49.0 && lat < 55.0 && lng > 14.1 && lng < 24.1;
  const inFinland = lat > 59.5 && lat < 70.1 && lng > 20 && lng < 31.6;
  const inLithuania = lat > 53.8 && lat < 56.5 && lng > 20.9 && lng < 26.9;
  const inEstonia = lat > 57.4 && lat < 59.9 && lng > 21.6 && lng < 28.3;
  const inIceland = lat > 63.0 && lat < 67.0 && lng > -25.0 && lng < -13.0;
  const inBalkans = inBulgaria || inGreece || inSerbia || inMacedonia || inRomania || inTurkey;
  const inWesternEurope = inItaly || inCzechia || inSlovakia || inGermany || inFrance || inSpain || inPoland || inFinland || inIceland || inLithuania || inEstonia;

  if (lat > 35 && lat < 72 && lng > -11 && lng < 40 && !inBalkans && !inWesternEurope) {
    regions.push('europe');
  }
  if (inBulgaria) regions.push('bulgaria');
  if (inGreece) regions.push('greece');
  if (inSerbia) regions.push('serbia');
  if (inMacedonia) regions.push('macedonia');
  if (inRomania) regions.push('romania');
  if (inTurkey) regions.push('turkey');
  if (inItaly) regions.push('italy');
  if (inCzechia) regions.push('czechia');
  if (inSlovakia) regions.push('slovakia');
  if (inGermany) regions.push('germany', 'dwd');
  // Denmark, beside the broad 'europe' box, which carries none of its cameras
  if (lat > 54.5 && lat < 57.8 && lng > 8.0 && lng < 15.3) regions.push('denmark');
  // Norway, Budapest and Bosnia and Herzegovina, inside the broad 'europe' box, which carries none of their cameras
  if (lat > 57.8 && lat < 71.4 && lng > 4.4 && lng < 31.3) regions.push('norway');
  if (lat > 47.3 && lat < 47.65 && lng > 18.9 && lng < 19.35) regions.push('budapest');
  if (lat > 42.5 && lat < 45.3 && lng > 15.7 && lng < 19.7) regions.push('bosnia');
  if (inFrance) regions.push('france');
  if (inSpain) regions.push('spain');
  // Basque Country (Open Data Euskadi) — explicit, since the DGT feed behind 'spain' does not cover it
  if (lat > 42.4 && lat < 43.6 && lng > -3.6 && lng < -1.6) regions.push('basque');
  // Madrid's own city cameras, which the DGT feed does not carry either
  if (lat > 40.25 && lat < 40.65 && lng > -3.95 && lng < -3.5) regions.push('madrid');
  // Andorra's roads, inside the 'spain' box
  if (lat > 42.4 && lat < 42.7 && lng > 1.38 && lng < 1.82) regions.push('andorra');
  if (inPoland) regions.push('poland');
  if (inFinland) regions.push('finland');
  /* Not folded into inWesternEurope: Sweden's box overlaps Norway, and
     the broad 'europe' region must still load there. */
  if (lat > 55.0 && lat < 69.2 && lng > 10.5 && lng < 24.3) regions.push('sweden');
  if (inIceland) regions.push('iceland');
  if (inLithuania) regions.push('lithuania');
  if (inEstonia) regions.push('estonia', 'tallinn');
  // Luxembourg (CITA) — inside the broad 'europe' box, which carries none of its cameras
  if (lat > 49.4 && lat < 50.2 && lng > 5.7 && lng < 6.6) regions.push('luxembourg');
  // Ireland (TII) and Scotland (Traffic Scotland)
  if (lat > 51.3 && lat < 55.5 && lng > -10.7 && lng < -5.9) regions.push('ireland');
  if (lat > 54.6 && lat < 60.9 && lng > -8.7 && lng < -0.7) regions.push('scotland');

  // Middle East
  const inMiddleEast = lat > 29 && lat < 34.5 && lng > 34 && lng < 36.5;
  if (inMiddleEast) regions.push('middle-east');

  // Japan
  if (lat > 24 && lat < 46 && lng > 122 && lng < 154) regions.push('japan', 'japan-rivers', 'japan-roads');

  // Seoul and Daegu, and Semarang in Java: the cities' own live cameras
  if (lat > 37.4 && lat < 37.75 && lng > 126.7 && lng < 127.25) regions.push('seoul');
  if (lat > 35.55 && lat < 36.35 && lng > 128.3 && lng < 128.85) regions.push('daegu');
  if (lat > -7.2 && lat < -6.85 && lng > 110.2 && lng < 110.6) regions.push('semarang');

  // Hong Kong
  if (lat > 22.1 && lat < 22.6 && lng > 113.8 && lng < 114.4) regions.push('hongkong');

  // Taiwan
  if (lat > 21.9 && lat < 25.3 && lng > 119.5 && lng < 122.1) regions.push('taiwan');

  // Thailand — mainland through the Gulf islands
  if (lat > 5.5 && lat < 20.5 && lng > 97.3 && lng < 105.7) regions.push('thailand');

  // Asia live webcams — spans West Asia (Turkey / Levant / Gulf) through Japan and Indonesia
  if (lat > -11 && lat < 46 && lng > 25 && lng < 155) regions.push('asia-live');

  // Asia (includes Middle East, SE Asia, overriding parts of china but that's ok they can both load)
  if ((lat > -10 && lat < 60 && lng > 60 && lng < 150)) regions.push('asia');
  // OpenCCTV across Asia — the countries with no open traffic-authority index
  // of their own. Split so a viewport over Jakarta does not also pay for Japan.
  if (lat > 18 && lat < 46 && lng > 73.5 && lng < 146) regions.push('eastasia');
  if (lat > -11 && lat < 24 && lng > 92 && lng < 130) regions.push('seasia');
  if (lat > 5 && lat < 56 && lng > 25 && lng < 92) regions.push('westasia');
  // Australia explicitly: its own state feeds, and Asia's for the cameras that region carries here
  if (lat > -45 && lat < -10 && lng > 110 && lng < 155) regions.push('australia', 'asia');
  if (lat > -29.3 && lat < -9 && lng > 137.9 && lng < 154) regions.push('queensland');
  // New Zealand (NZTA)
  if (lat > -47.5 && lat < -34 && lng > 166 && lng < 179) regions.push('newzealand');
  if (lat > -41.2 && lat < -38.4 && lng > 174.6 && lng < 177.0) regions.push('horizons');
  // South Africa (SANRAL)
  if (lat > -35 && lat < -22 && lng > 16.3 && lng < 33) regions.push('south-africa');
  // Durham Region (Ontario) and ALERTCalifornia's wildfire cameras
  if (lat > 43.75 && lat < 44.55 && lng > -79.25 && lng < -78.55) regions.push('durham');
  if (lat > 32.4 && lat < 42.1 && lng > -124.6 && lng < -114.0) regions.push('alertcalifornia');
  // North East England, Puerto Rico, Cologne, Brno and Geneva
  if (lat > 54.3 && lat < 55.95 && lng > -2.9 && lng < -1.0) regions.push('northeast-england');
  if (lat > 17.8 && lat < 18.6 && lng > -67.4 && lng < -65.2) regions.push('puerto-rico');
  if (lat > 50.83 && lat < 51.09 && lng > 6.77 && lng < 7.17) regions.push('koeln');
  if (lat > 49.08 && lat < 49.32 && lng > 16.42 && lng < 16.8) regions.push('brno');
  if (lat > 46.12 && lat < 46.38 && lng > 5.93 && lng < 6.33) regions.push('geneva');
  // Croatia
  if (lat > 42.3 && lat < 46.6 && lng > 13.4 && lng < 19.5) regions.push('croatia');
  // Macau
  if (lat > 22.1 && lat < 22.22 && lng > 113.52 && lng < 113.61) regions.push('macau');
  // Volcano observatories: Hawaiʻi; Etna and the Aeolian Islands
  if (lat > 18.8 && lat < 20.4 && lng > -156.2 && lng < -154.7) regions.push('hvo');
  if (lat > 37.3 && lat < 38.95 && lng > 14.5 && lng < 15.5) regions.push('ingv');
  // Chungju, Ansan and Yogyakarta
  if (lat > 36.8 && lat < 37.2 && lng > 127.7 && lng < 128.1) regions.push('chungju');
  if (lat > 37.15 && lat < 37.4 && lng > 126.5 && lng < 126.98) regions.push('ansan');
  if (lat > -7.88 && lat < -7.7 && lng > 110.3 && lng < 110.45) regions.push('yogyakarta');
  // Busan and Asan
  if (lat > 34.95 && lat < 35.45 && lng > 128.75 && lng < 129.35) regions.push('busan');
  if (lat > 36.55 && lat < 37.05 && lng > 126.75 && lng < 127.25) regions.push('asan');
  // Geoje, Yeosu and Jecheon
  if (lat > 34.6 && lat < 35.1 && lng > 128.35 && lng < 128.85) regions.push('geoje');
  if (lat > 34.4 && lat < 35.05 && lng > 127.4 && lng < 127.95) regions.push('yeosu');
  if (lat > 36.9 && lat < 37.3 && lng > 127.9 && lng < 128.5) regions.push('jecheon');
  // Chile, with Easter Island and its Antarctic station
  if (lat < -17 && lng > -110 && lng < -53) regions.push('chile');

  // Live webcams for regions with no traffic-authority feed of their own
  // Latin America + Caribbean (incl. Bermuda at 32.3N)
  if (lat > -56 && lat < 33 && lng > -119 && lng < -34) regions.push('latam-live');
  // Africa (Cape Verde in the west through Seychelles in the east)
  if (lat > -35 && lat < 36 && lng > -26 && lng < 57) regions.push('africa-live');
  // European gaps (Azores in the west through northern Norway)
  if (lat > 35 && lat < 72 && lng > -32 && lng < 32) regions.push('europe-live');

  /* Public webcams. The Dutch box is the one netherlands.ts filters on; the other
     three are drawn round what those arrays actually hold, Canaries and Nordkapp
     included, rather than round the continents in the abstract. */
  if (lat > 50.7 && lat < 53.7 && lng > 3.3 && lng < 7.3) regions.push('public-webcams-nl');
  if (lat > 27 && lat < 72 && lng > -18 && lng < 31) regions.push('public-webcams-europe');
  if (lat > 11 && lat < 52 && lng > -124 && lng < -59) regions.push('public-webcams-americas');
  if (lat > -35 && lat < 62 && lng > 30 && lng < 152) regions.push('public-webcams-rest');

  return regions.length > 0 ? regions : ['uk', 'us-east']; // Default fallback
}
