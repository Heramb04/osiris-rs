/**
 * OSIRIS — geodesic primitives
 *
 * The measurement floor for the AOI tools. Everything here is spherical rather
 * than ellipsoidal: on WGS84 that costs up to ~0.5% on distance, which is well
 * inside the error of the positions being measured (an ADS-B fix is good to
 * tens of metres at best) and buys formulas that are exact, cheap, and easy to
 * check against a closed form.
 *
 * Every function takes and returns [lng, lat] in degrees, matching GeoJSON
 * axis order, because that is what the map and the exports speak. Getting this
 * backwards is the single most common bug in geospatial code, so the order is
 * never varied — not even for "convenience" helpers.
 */

/** Mean Earth radius (IUGG), km. */
export const EARTH_RADIUS_KM = 6371;

export type LngLat = [number, number];

const toRad = (deg: number) => (deg * Math.PI) / 180;
const toDeg = (rad: number) => (rad * 180) / Math.PI;

/** Great-circle distance in km. */
export function haversine(a: LngLat, b: LngLat): number {
  const [lng1, lat1] = a;
  const [lng2, lat2] = b;
  const dLat = toRad(lat2 - lat1);
  const dLng = toRad(lng2 - lng1);
  const s =
    Math.sin(dLat / 2) ** 2 +
    Math.cos(toRad(lat1)) * Math.cos(toRad(lat2)) * Math.sin(dLng / 2) ** 2;
  return 2 * EARTH_RADIUS_KM * Math.asin(Math.min(1, Math.sqrt(s)));
}
