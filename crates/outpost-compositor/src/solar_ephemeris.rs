//! JPL approximate Keplerian elements, Table 1 (1800–2050).
//! https://ssd.jpl.nasa.gov/planets/approx_pos.html
//! J2000 ecliptic coordinates in AU. UTC-day input is sufficient for this
//! visual approximation; this is not a navigation ephemeris. Earth is EM barycenter.
// Meeus GMST, UTC substituted for UT1 (adequate for visual time-of-day).
// https://astrogreg.com/snippets/greenwichMeanSiderealTimeMeeus.html
pub fn greenwich_sidereal_angle(day: f64) -> f64 {
    let days = day - 2451545.0;
    let t = days / 36525.0;
    (280.46061837 + 360.98564736629 * days + 0.000387933 * t * t - t * t * t / 38710000.0)
        .rem_euclid(360.0)
        .to_radians()
}

const ELEMENTS: [[[f64; 6]; 2]; 8] = [
    [
        [
            0.38709927,
            0.20563593,
            7.00497902,
            252.25032350,
            77.45779628,
            48.33076593,
        ],
        [
            0.00000037,
            0.00001906,
            -0.00594749,
            149472.67411175,
            0.16047689,
            -0.12534081,
        ],
    ],
    [
        [
            0.72333566,
            0.00677672,
            3.39467605,
            181.97909950,
            131.60246718,
            76.67984255,
        ],
        [
            0.00000390,
            -0.00004107,
            -0.00078890,
            58517.81538729,
            0.00268329,
            -0.27769418,
        ],
    ],
    [
        [
            1.00000261,
            0.01671123,
            -0.00001531,
            100.46457166,
            102.93768193,
            0.0,
        ],
        [
            0.00000562,
            -0.00004392,
            -0.01294668,
            35999.37244981,
            0.32327364,
            0.0,
        ],
    ],
    [
        [
            1.52371034,
            0.09339410,
            1.84969142,
            -4.55343205,
            -23.94362959,
            49.55953891,
        ],
        [
            0.00001847,
            0.00007882,
            -0.00813131,
            19140.30268499,
            0.44441088,
            -0.29257343,
        ],
    ],
    [
        [
            5.20288700,
            0.04838624,
            1.30439695,
            34.39644051,
            14.72847983,
            100.47390909,
        ],
        [
            -0.00011607,
            -0.00013253,
            -0.00183714,
            3034.74612775,
            0.21252668,
            0.20469106,
        ],
    ],
    [
        [
            9.53667594,
            0.05386179,
            2.48599187,
            49.95424423,
            92.59887831,
            113.66242448,
        ],
        [
            -0.00125060,
            -0.00050991,
            0.00193609,
            1222.49362201,
            -0.41897216,
            -0.28867794,
        ],
    ],
    [
        [
            19.18916464,
            0.04725744,
            0.77263783,
            313.23810451,
            170.95427630,
            74.01692503,
        ],
        [
            -0.00196176,
            -0.00004397,
            -0.00242939,
            428.48202785,
            0.40805281,
            0.04240589,
        ],
    ],
    [
        [
            30.06992276,
            0.00859048,
            1.77004347,
            -55.12002969,
            44.96476227,
            131.78422574,
        ],
        [
            0.00026291,
            0.00005105,
            0.00035372,
            218.45945325,
            -0.32241464,
            -0.00508664,
        ],
    ],
];
pub fn bounded_day(day: f64) -> f64 {
    if day.is_finite() {
        day.clamp(2378496.5, 2469807.5)
    } else {
        2451545.0
    }
}
pub fn day_from_unix(seconds: f64) -> f64 {
    bounded_day((seconds / 86400.0) + 2440587.5)
}
pub fn position(index: usize, day: f64) -> [f64; 3] {
    let t = (bounded_day(day) - 2451545.0) / 36525.0;
    let base = ELEMENTS[index];
    let e: [f64; 6] = std::array::from_fn(|i| base[0][i] + base[1][i] * t);
    let [a, ec, inc, l, peri, node] = e;
    let m = (l - peri).to_radians().rem_euclid(std::f64::consts::TAU);
    let mut anomaly = m;
    for _ in 0..12 {
        anomaly -= (anomaly - ec * anomaly.sin() - m) / (1.0 - ec * anomaly.cos());
    }
    let x = a * (anomaly.cos() - ec);
    let y = a * (1.0 - ec * ec).sqrt() * anomaly.sin();
    let (sw, cw) = (peri - node).to_radians().sin_cos();
    let (sn, cn) = node.to_radians().sin_cos();
    let (si, ci) = inc.to_radians().sin_cos();
    [
        (cw * cn - sw * sn * ci) * x + (-sw * cn - cw * sn * ci) * y,
        (cw * sn + sw * cn * ci) * x + (-sw * sn + cw * cn * ci) * y,
        sw * si * x + cw * si * y,
    ]
}
/// Approximate geocentric Moon vector in J2000 ecliptic AU.
/// Schlyter's low-precision lunar elements and principal solar perturbations:
/// https://www.stjarnhimlen.se/comp/ppcomp.html sections 4, 6–9.
/// UTC is sufficient here; this is a visual ephemeris, not navigation data.
pub fn moon_position(day: f64) -> [f64; 3] {
    let d = bounded_day(day) - 2451543.5;
    let rad = |degrees: f64| degrees.rem_euclid(360.0).to_radians();
    let n = rad(125.1228 - 0.0529538083 * d);
    let w = rad(318.0634 + 0.1643573223 * d);
    let m = rad(115.3654 + 13.0649929509 * d);
    let inc = 5.1454f64.to_radians();
    let e = 0.0549;
    let mut anomaly = m;
    for _ in 0..8 {
        anomaly -= (anomaly - e * anomaly.sin() - m) / (1.0 - e * anomaly.cos());
    }
    let x = 60.2666 * (anomaly.cos() - e);
    let y = 60.2666 * (1.0 - e * e).sqrt() * anomaly.sin();
    let v = y.atan2(x) + w;
    let xh = n.cos() * v.cos() - n.sin() * v.sin() * inc.cos();
    let yh = n.sin() * v.cos() + n.cos() * v.sin() * inc.cos();
    let zh = v.sin() * inc.sin();
    let ms = rad(356.0470 + 0.9856002585 * d);
    let ls = ms + rad(282.9404 + 4.70935e-5 * d);
    let lm = m + w + n;
    let elong = lm - ls;
    let f = lm - n;
    let lon_correction = -1.274 * (m - 2.0 * elong).sin() + 0.658 * (2.0 * elong).sin()
        - 0.186 * ms.sin()
        - 0.059 * (2.0 * m - 2.0 * elong).sin()
        - 0.057 * (m - 2.0 * elong + ms).sin()
        + 0.053 * (m + 2.0 * elong).sin()
        + 0.046 * (2.0 * elong - ms).sin()
        + 0.041 * (m - ms).sin()
        - 0.035 * elong.sin()
        - 0.031 * (m + ms).sin()
        - 0.015 * (2.0 * f - 2.0 * elong).sin()
        + 0.011 * (m - 4.0 * elong).sin();
    let lat_correction = -0.173 * (f - 2.0 * elong).sin()
        - 0.055 * (m - f - 2.0 * elong).sin()
        - 0.046 * (m + f - 2.0 * elong).sin()
        + 0.033 * (f + 2.0 * elong).sin()
        + 0.017 * (2.0 * m + f).sin();
    // Rotate equinox-of-date longitude into the renderer's J2000 frame.
    let lon = yh.atan2(xh) + (lon_correction - 3.82394e-5 * d).to_radians();
    let lat = zh.atan2(xh.hypot(yh)) + lat_correction.to_radians();
    let radius = (x.hypot(y) - 0.58 * (m - 2.0 * elong).cos() - 0.46 * (2.0 * elong).cos())
        * 6378.14
        / 149_597_870.7;
    [
        radius * lon.cos() * lat.cos(),
        radius * lon.sin() * lat.cos(),
        radius * lat.sin(),
    ]
}
#[cfg(test)]
pub fn date_label(day: f64) -> String {
    // Proleptic Gregorian civil date from Unix days, Howard Hinnant's algorithm.
    let z = (bounded_day(day) - 2440587.5).floor() as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    format!("{year:04}-{month:02}-{d:02}")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lunar_position_matches_published_worked_example() {
        // Schlyter tutorial, 1990-04-19 00:00 UTC, section 8.
        let day = 2448000.5;
        let [x, y, z] = moon_position(day);
        let radius = (x * x + y * y + z * z).sqrt();
        let longitude =
            (y.atan2(x).to_degrees() + 3.82394e-5 * (day - 2451543.5)).rem_euclid(360.0);
        assert!((longitude - 306.9484).abs() < 0.002);
        assert!((z.atan2(x.hypot(y)).to_degrees() + 0.5856).abs() < 0.002);
        assert!((radius * 149_597_870.7 / 6378.14 - 60.6779).abs() < 0.002);
        assert_eq!(day_from_unix(43200.0), 2440588.0);
    }
    #[test]
    fn lunar_orbit_varies_with_hours_and_has_real_distance_variation() {
        let mut min = f64::MAX;
        let mut max = 0.0f64;
        for hour in 0..720 {
            let day = 2461396.5 + hour as f64 / 24.0;
            let p = moon_position(day);
            assert_ne!(p, moon_position(day + 1.0 / 24.0));
            let r = p.iter().map(|v| v * v).sum::<f64>().sqrt() * 149_597_870.7;
            assert!((350000.0..410000.0).contains(&r));
            min = min.min(r);
            max = max.max(r);
        }
        assert!(max - min > 20000.0);
    }
    #[test]
    fn agrees_with_independent_horizons_vectors() {
        // JPL Horizons heliocentric J2000 ecliptic AU, barycenters 3/4/5,
        // TDB epochs 2000-01-01 12:00 and 2026-12-22 00:00. Approximation
        // tolerances reflect Table 1 accuracy, not numerical solver precision.
        for (index, day, expected, tolerance) in [
            (
                2,
                2451545.0,
                [
                    -1.771587841839055E-01,
                    9.672193524609504E-01,
                    -1.139275508446145E-06,
                ],
                0.00015,
            ),
            (
                2,
                2461396.5,
                [
                    4.141508480942748E-03,
                    9.837390283589309E-01,
                    -6.159670137717973E-05,
                ],
                0.00015,
            ),
            (
                3,
                2451545.0,
                [
                    1.390715921746287E+00,
                    -1.341631815233992E-02,
                    -3.446766277585426E-02,
                ],
                0.0006,
            ),
            (
                3,
                2461396.5,
                [
                    -9.168371645730756E-01,
                    1.359_031_949_478_97,
                    5.096068838241078E-02,
                ],
                0.0006,
            ),
            (
                4,
                2451545.0,
                [
                    4.001177161126058E+00,
                    2.938576106966103E+00,
                    -1.017_852_766_337_44E-1,
                ],
                0.012,
            ),
            (
                4,
                2461396.5,
                [
                    -3.939968694915403E+00,
                    3.592984667610891E+00,
                    7.322646382304245E-02,
                ],
                0.012,
            ),
        ] {
            let actual = position(index, day);
            let error = actual
                .iter()
                .zip(expected)
                .map(|(a, b)| (a - b) * (a - b))
                .sum::<f64>()
                .sqrt();
            assert!(error < tolerance, "planet {index} day {day}: {error} AU");
        }
    }
    #[test]
    fn date_and_validity_are_bounded() {
        assert_eq!(day_from_unix(0.0), 2440587.5);
        assert_eq!(date_label(2451545.0), "2000-01-01");
        assert_eq!(date_label(2460369.5), "2024-02-29");
        assert_eq!(bounded_day(f64::NAN), 2451545.0);
        assert_eq!(bounded_day(0.0), 2378496.5);
    }
    #[test]
    fn positions_change_with_date_and_stay_in_orbital_bounds() {
        for (i, range) in [
            (0, (0.30, 0.48)),
            (1, (0.71, 0.74)),
            (2, (0.98, 1.02)),
            (3, (1.37, 1.67)),
            (4, (4.9, 5.5)),
            (5, (8.9, 10.2)),
            (6, (18.1, 20.2)),
            (7, (29.7, 30.5)),
        ] {
            for day in [2378496.5, 2451545.0, 2461396.5, 2469807.5] {
                let p = position(i, day);
                let radius = p.iter().map(|x| x * x).sum::<f64>().sqrt();
                assert!(radius > range.0 && radius < range.1, "planet {i}: {radius}");
                assert_ne!(
                    p,
                    position(
                        i,
                        if day < 2378506.5 {
                            day + 10.0
                        } else {
                            day - 10.0
                        }
                    )
                );
            }
        }
    }
}
