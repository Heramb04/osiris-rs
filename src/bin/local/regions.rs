//! Region rules ported from bench/reference/regions.ts (see docs/UPSTREAM-LICENSE).
pub fn near(lat: f64, lng: f64) -> Vec<&'static str> {
    let mut regions = Vec::new();
    if lat > 49.0 && lat < 61.0 && lng > -8.0 && lng < 2.0 {
        regions.extend(["uk"]);
    }
    if lat > 24.0 && lat < 49.0 && lng > -85.0 && lng < -66.0 {
        regions.extend(["us-east"]);
    }
    if lat > 24.0 && lat < 49.0 && lng > -125.0 && lng < -100.0 {
        regions.extend(["us-west"]);
    }
    if lat > 36.9 && lat < 42.1 && lng > -114.2 && lng < -108.9 {
        regions.extend(["utah"]);
    }
    if lat > 41.9 && lat < 46.3 && lng > -124.6 && lng < -116.4 {
        regions.extend(["oregon"]);
    }
    if lat > 34.9 && lat < 42.1 && lng > -120.1 && lng < -113.9 {
        regions.extend(["nevada"]);
    }
    if lat > 41.9 && lat < 49.1 && lng > -117.3 && lng < -111.0 {
        regions.extend(["idaho"]);
    }
    if lat > 25.8 && lat < 36.6 && lng > -106.7 && lng < -93.4 {
        regions.extend(["texas"]);
    }
    if lat > 24.0 && lat < 49.0 && lng > -105.0 && lng < -80.0 {
        regions.extend(["us-central"]);
    }
    if lat > 41.6 && lat < 48.3 && lng > -90.5 && lng < -82.1 {
        regions.extend(["michigan"]);
    }
    if lat > 37.7 && lat < 41.9 && lng > -88.2 && lng < -84.6 {
        regions.extend(["indiana"]);
    }
    if lat > 40.3 && lat < 43.6 && lng > -96.7 && lng < -90.1 {
        regions.extend(["iowa"]);
    }
    if lat > 28.8 && lat < 33.1 && lng > -94.2 && lng < -88.6 {
        regions.extend(["louisiana"]);
    }
    if lat > 24.4 && lat < 31.1 && lng > -87.7 && lng < -79.9 {
        regions.extend(["florida"]);
    }
    if lat > 30.3 && lat < 35.1 && lng > -85.7 && lng < -80.8 {
        regions.extend(["georgia"]);
    }
    if lat > 31.9 && lat < 35.3 && lng > -83.5 && lng < -78.4 {
        regions.extend(["southcarolina"]);
    }
    if lat > 33.8 && lat < 36.6 && lng > -84.4 && lng < -75.4 {
        regions.extend(["northcarolina"]);
    }
    if lat > 38.4 && lat < 39.9 && lng > -75.85 && lng < -74.95 {
        regions.extend(["delaware"]);
    }
    if lat > 36.4 && lat < 39.6 && lng > -83.8 && lng < -75.1 {
        regions.extend(["virginia"]);
    }
    if lat > 31.3 && lat < 37.1 && lng > -115.0 && lng < -109.0 {
        regions.extend(["arizona"]);
    }
    if lat > 37.85 && lat < 39.8 && lng > -79.55 && lng < -74.95 {
        regions.extend(["maryland"]);
    }
    if lat > 42.0 && lat < 70.0 && lng > -141.0 && lng < -52.0 {
        regions.extend(["canada", "canada-511"]);
    }
    if lat > 51.0 && lat < 71.6 && lng > -170.0 && lng < -129.9 {
        regions.extend(["alaska"]);
    }
    if lat > 53.3 && lat < 53.8 && lng > -114.0 && lng < -113.2 {
        regions.extend(["edmonton"]);
    }
    if lat > 50.8 && lat < 51.3 && lng > -114.4 && lng < -113.8 {
        regions.extend(["calgary"]);
    }
    if lat > 43.4 && lat < 49.5 && lng > -97.3 && lng < -89.4 {
        regions.extend(["minnesota"]);
    }
    if lat > 36.9 && lat < 41.1 && lng > -109.1 && lng < -102.0 {
        regions.extend(["colorado"]);
    }
    if lat > 39.9 && lat < 43.1 && lng > -104.1 && lng < -95.3 {
        regions.extend(["nebraska"]);
    }
    if lat > 36.9 && lat < 40.1 && lng > -102.1 && lng < -94.5 {
        regions.extend(["kansas"]);
    }
    if lat > 42.6 && lat < 47.5 && lng > -73.5 && lng < -66.8 {
        regions.extend(["new-england"]);
    }
    if lat > 40.4 && lat < 45.1 && lng > -79.8 && lng < -71.8 {
        regions.extend(["new-york"]);
    }
    if lat > 38.85 && lat < 41.4 && lng > -75.6 && lng < -73.85 {
        regions.extend(["new-jersey"]);
    }
    if lat > 39.7 && lat < 42.3 && lng > -80.6 && lng < -74.6 {
        regions.extend(["pennsylvania"]);
    }
    if lat > 40.9 && lat < 42.1 && lng > -73.8 && lng < -71.7 {
        regions.extend(["connecticut"]);
    }
    if lat > 35.9 && lat < 40.7 && lng > -95.8 && lng < -89.0 {
        regions.extend(["missouri"]);
    }
    if lat > 29.9 && lat < 30.8 && lng > -98.2 && lng < -97.3 {
        regions.extend(["austin"]);
    }
    if lat > 30.1 && lat < 35.1 && lng > -88.6 && lng < -84.8 {
        regions.extend(["alabama"]);
    }
    if lat > 42.4 && lat < 46.0 && lng > -104.1 && lng < -96.4 {
        regions.extend(["south-dakota"]);
    }
    if lat > 44.3 && lat < 49.1 && lng > -116.1 && lng < -104.0 {
        regions.extend(["montana"]);
    }
    if lat > 37.85 && lat < 38.25 && lng > -84.7 && lng < -84.25 {
        regions.extend(["lexington"]);
    }
    if lat > 30.0 && lat < 35.1 && lng > -91.7 && lng < -88.0 {
        regions.extend(["mississippi"]);
    }
    if lat > 37.1 && lat < 40.7 && lng > -82.7 && lng < -77.6 {
        regions.extend(["west-virginia"]);
    }
    if lat > 43.7 && lat < 44.45 && lng > -79.9 && lng < -79.05 {
        regions.extend(["york-region"]);
    }
    if lat > 42.4 && lat < 47.4 && lng > -93.0 && lng < -86.2 {
        regions.extend(["wisconsin"]);
    }
    if lat > 38.2 && lat < 42.4 && lng > -85.0 && lng < -80.3 {
        regions.extend(["ohio"]);
    }
    if lat > 31.3 && lat < 37.05 && lng > -109.1 && lng < -103.0 {
        regions.extend(["new-mexico"]);
    }
    if lat > 38.8 && lat < 38.95 && lng > -77.2 && lng < -77.0 {
        regions.extend(["arlington"]);
    }
    if lat > 47.45 && lat < 47.8 && lng > -122.5 && lng < -122.2 {
        regions.extend(["seattle"]);
    }
    if lat > 47.05 && lat < 47.85 && lng > -122.6 && lng < -121.0 {
        regions.extend(["king-county"]);
    }
    if lat > 45.8 && lat < 49.1 && lng > -104.2 && lng < -96.4 {
        regions.extend(["north-dakota"]);
    }
    if lat > 38.85 && lat < 39.1 && lng > -95.45 && lng < -95.1 {
        regions.extend(["lawrence"]);
    }
    if lat > 31.95 && lat < 33.0 && lng > -81.4 && lng < -80.3 {
        regions.extend(["beaufort"]);
    }
    if lat > 13.0 && lat < 72.0 && (lng < -60.0 || (lng > 144.0 && lng < 146.0)) {
        regions.extend(["usgs-rivers"]);
    }
    if lat > 18.0 && lat < 72.0 && (lng < -109.0 || lng > 170.0) {
        regions.extend(["usgs-volcanoes"]);
    }
    let in_bulgaria = lat > 41.0 && lat < 44.5 && lng > 22.0 && lng < 29.5;
    let in_greece = lat > 34.5 && lat < 41.8 && lng > 19.0 && lng < 30.0;
    let in_serbia = lat > 42.0 && lat < 46.5 && lng > 18.8 && lng < 23.3;
    let in_macedonia = lat > 40.8 && lat < 42.8 && lng > 20.4 && lng < 23.2;
    let in_romania = lat > 43.5 && lat < 48.5 && lng > 20.0 && lng < 29.8;
    let in_turkey = lat > 35.5 && lat < 42.5 && lng > 25.5 && lng < 45.0;
    let in_italy = lat > 36.0 && lat < 47.5 && lng > 6.5 && lng < 18.5;
    let in_czechia = lat > 48.5 && lat < 51.1 && lng > 12.0 && lng < 18.9;
    let in_slovakia = lat > 47.7 && lat < 49.6 && lng > 16.8 && lng < 22.6;
    let in_germany = lat > 47.0 && lat < 55.1 && lng > 5.8 && lng < 15.1;
    let in_france = lat > 42.3 && lat < 51.1 && lng > -5.0 && lng < 8.3;
    let in_spain = lat > 27.0 && lat < 43.8 && lng > -18.2 && lng < 4.4;
    let in_poland = lat > 49.0 && lat < 55.0 && lng > 14.1 && lng < 24.1;
    let in_finland = lat > 59.5 && lat < 70.1 && lng > 20.0 && lng < 31.6;
    let in_lithuania = lat > 53.8 && lat < 56.5 && lng > 20.9 && lng < 26.9;
    let in_estonia = lat > 57.4 && lat < 59.9 && lng > 21.6 && lng < 28.3;
    let in_iceland = lat > 63.0 && lat < 67.0 && lng > -25.0 && lng < -13.0;
    let in_balkans =
        in_bulgaria || in_greece || in_serbia || in_macedonia || in_romania || in_turkey;
    let in_western_europe = in_italy
        || in_czechia
        || in_slovakia
        || in_germany
        || in_france
        || in_spain
        || in_poland
        || in_finland
        || in_iceland
        || in_lithuania
        || in_estonia;
    if lat > 35.0 && lat < 72.0 && lng > -11.0 && lng < 40.0 && !in_balkans && !in_western_europe {
        regions.push("europe");
    }
    if in_bulgaria {
        regions.extend(["bulgaria"]);
    }
    if in_greece {
        regions.extend(["greece"]);
    }
    if in_serbia {
        regions.extend(["serbia"]);
    }
    if in_macedonia {
        regions.extend(["macedonia"]);
    }
    if in_romania {
        regions.extend(["romania"]);
    }
    if in_turkey {
        regions.extend(["turkey"]);
    }
    if in_italy {
        regions.extend(["italy"]);
    }
    if in_czechia {
        regions.extend(["czechia"]);
    }
    if in_slovakia {
        regions.extend(["slovakia"]);
    }
    if in_germany {
        regions.extend(["germany", "dwd"]);
    }
    if lat > 54.5 && lat < 57.8 && lng > 8.0 && lng < 15.3 {
        regions.extend(["denmark"]);
    }
    if lat > 57.8 && lat < 71.4 && lng > 4.4 && lng < 31.3 {
        regions.extend(["norway"]);
    }
    if lat > 47.3 && lat < 47.65 && lng > 18.9 && lng < 19.35 {
        regions.extend(["budapest"]);
    }
    if lat > 42.5 && lat < 45.3 && lng > 15.7 && lng < 19.7 {
        regions.extend(["bosnia"]);
    }
    if in_france {
        regions.extend(["france"]);
    }
    if in_spain {
        regions.extend(["spain"]);
    }
    if lat > 42.4 && lat < 43.6 && lng > -3.6 && lng < -1.6 {
        regions.extend(["basque"]);
    }
    if lat > 40.25 && lat < 40.65 && lng > -3.95 && lng < -3.5 {
        regions.extend(["madrid"]);
    }
    if lat > 42.4 && lat < 42.7 && lng > 1.38 && lng < 1.82 {
        regions.extend(["andorra"]);
    }
    if in_poland {
        regions.extend(["poland"]);
    }
    if in_finland {
        regions.extend(["finland"]);
    }
    if lat > 55.0 && lat < 69.2 && lng > 10.5 && lng < 24.3 {
        regions.extend(["sweden"]);
    }
    if in_iceland {
        regions.extend(["iceland"]);
    }
    if in_lithuania {
        regions.extend(["lithuania"]);
    }
    if in_estonia {
        regions.extend(["estonia", "tallinn"]);
    }
    if lat > 49.4 && lat < 50.2 && lng > 5.7 && lng < 6.6 {
        regions.extend(["luxembourg"]);
    }
    if lat > 51.3 && lat < 55.5 && lng > -10.7 && lng < -5.9 {
        regions.extend(["ireland"]);
    }
    if lat > 54.6 && lat < 60.9 && lng > -8.7 && lng < -0.7 {
        regions.extend(["scotland"]);
    }
    let in_middle_east = lat > 29.0 && lat < 34.5 && lng > 34.0 && lng < 36.5;
    if in_middle_east {
        regions.extend(["middle-east"]);
    }
    if lat > 24.0 && lat < 46.0 && lng > 122.0 && lng < 154.0 {
        regions.extend(["japan", "japan-rivers", "japan-roads"]);
    }
    if lat > 37.4 && lat < 37.75 && lng > 126.7 && lng < 127.25 {
        regions.extend(["seoul"]);
    }
    if lat > 35.55 && lat < 36.35 && lng > 128.3 && lng < 128.85 {
        regions.extend(["daegu"]);
    }
    if lat > -7.2 && lat < -6.85 && lng > 110.2 && lng < 110.6 {
        regions.extend(["semarang"]);
    }
    if lat > 22.1 && lat < 22.6 && lng > 113.8 && lng < 114.4 {
        regions.extend(["hongkong"]);
    }
    if lat > 21.9 && lat < 25.3 && lng > 119.5 && lng < 122.1 {
        regions.extend(["taiwan"]);
    }
    if lat > 5.5 && lat < 20.5 && lng > 97.3 && lng < 105.7 {
        regions.extend(["thailand"]);
    }
    if lat > -11.0 && lat < 46.0 && lng > 25.0 && lng < 155.0 {
        regions.extend(["asia-live"]);
    }
    if lat > -10.0 && lat < 60.0 && lng > 60.0 && lng < 150.0 {
        regions.extend(["asia"]);
    }
    if lat > 18.0 && lat < 46.0 && lng > 73.5 && lng < 146.0 {
        regions.extend(["eastasia"]);
    }
    if lat > -11.0 && lat < 24.0 && lng > 92.0 && lng < 130.0 {
        regions.extend(["seasia"]);
    }
    if lat > 5.0 && lat < 56.0 && lng > 25.0 && lng < 92.0 {
        regions.extend(["westasia"]);
    }
    if lat > -45.0 && lat < -10.0 && lng > 110.0 && lng < 155.0 {
        regions.extend(["australia", "asia"]);
    }
    if lat > -29.3 && lat < -9.0 && lng > 137.9 && lng < 154.0 {
        regions.extend(["queensland"]);
    }
    if lat > -47.5 && lat < -34.0 && lng > 166.0 && lng < 179.0 {
        regions.extend(["newzealand"]);
    }
    if lat > -41.2 && lat < -38.4 && lng > 174.6 && lng < 177.0 {
        regions.extend(["horizons"]);
    }
    if lat > -35.0 && lat < -22.0 && lng > 16.3 && lng < 33.0 {
        regions.extend(["south-africa"]);
    }
    if lat > 43.75 && lat < 44.55 && lng > -79.25 && lng < -78.55 {
        regions.extend(["durham"]);
    }
    if lat > 32.4 && lat < 42.1 && lng > -124.6 && lng < -114.0 {
        regions.extend(["alertcalifornia"]);
    }
    if lat > 54.3 && lat < 55.95 && lng > -2.9 && lng < -1.0 {
        regions.extend(["northeast-england"]);
    }
    if lat > 17.8 && lat < 18.6 && lng > -67.4 && lng < -65.2 {
        regions.extend(["puerto-rico"]);
    }
    if lat > 50.83 && lat < 51.09 && lng > 6.77 && lng < 7.17 {
        regions.extend(["koeln"]);
    }
    if lat > 49.08 && lat < 49.32 && lng > 16.42 && lng < 16.8 {
        regions.extend(["brno"]);
    }
    if lat > 46.12 && lat < 46.38 && lng > 5.93 && lng < 6.33 {
        regions.extend(["geneva"]);
    }
    if lat > 42.3 && lat < 46.6 && lng > 13.4 && lng < 19.5 {
        regions.extend(["croatia"]);
    }
    if lat > 22.1 && lat < 22.22 && lng > 113.52 && lng < 113.61 {
        regions.extend(["macau"]);
    }
    if lat > 18.8 && lat < 20.4 && lng > -156.2 && lng < -154.7 {
        regions.extend(["hvo"]);
    }
    if lat > 37.3 && lat < 38.95 && lng > 14.5 && lng < 15.5 {
        regions.extend(["ingv"]);
    }
    if lat > 36.8 && lat < 37.2 && lng > 127.7 && lng < 128.1 {
        regions.extend(["chungju"]);
    }
    if lat > 37.15 && lat < 37.4 && lng > 126.5 && lng < 126.98 {
        regions.extend(["ansan"]);
    }
    if lat > -7.88 && lat < -7.7 && lng > 110.3 && lng < 110.45 {
        regions.extend(["yogyakarta"]);
    }
    if lat > 34.95 && lat < 35.45 && lng > 128.75 && lng < 129.35 {
        regions.extend(["busan"]);
    }
    if lat > 36.55 && lat < 37.05 && lng > 126.75 && lng < 127.25 {
        regions.extend(["asan"]);
    }
    if lat > 34.6 && lat < 35.1 && lng > 128.35 && lng < 128.85 {
        regions.extend(["geoje"]);
    }
    if lat > 34.4 && lat < 35.05 && lng > 127.4 && lng < 127.95 {
        regions.extend(["yeosu"]);
    }
    if lat > 36.9 && lat < 37.3 && lng > 127.9 && lng < 128.5 {
        regions.extend(["jecheon"]);
    }
    if lat < -17.0 && lng > -110.0 && lng < -53.0 {
        regions.extend(["chile"]);
    }
    if lat > -56.0 && lat < 33.0 && lng > -119.0 && lng < -34.0 {
        regions.extend(["latam-live"]);
    }
    if lat > -35.0 && lat < 36.0 && lng > -26.0 && lng < 57.0 {
        regions.extend(["africa-live"]);
    }
    if lat > 35.0 && lat < 72.0 && lng > -32.0 && lng < 32.0 {
        regions.extend(["europe-live"]);
    }
    if lat > 50.7 && lat < 53.7 && lng > 3.3 && lng < 7.3 {
        regions.extend(["public-webcams-nl"]);
    }
    if lat > 27.0 && lat < 72.0 && lng > -18.0 && lng < 31.0 {
        regions.extend(["public-webcams-europe"]);
    }
    if lat > 11.0 && lat < 52.0 && lng > -124.0 && lng < -59.0 {
        regions.extend(["public-webcams-americas"]);
    }
    if lat > -35.0 && lat < 62.0 && lng > 30.0 && lng < 152.0 {
        regions.extend(["public-webcams-rest"]);
    }
    if regions.is_empty() {
        regions.extend(["uk", "us-east"])
    }
    regions
}
