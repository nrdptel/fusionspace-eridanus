"""ERA5 cuts for the descent-wind report's public team logs (issue #1605).

The descent-wind report (`cargo xtask descent-wind`) compares the wind read from a GPS-tracked
descent with ERA5's at the launch site and hour. RocketPy ships ERA5 files for its own example
logs; for the team logs read from their own repositories, this script makes the files.

For each case it:

1. takes the Climate Data Store's netCDF-4 download, requested as `REQUEST` gives (the dataset
   *ERA5 hourly data on pressure levels from 1940 to present*, the four variables HPR Sim reads,
   the levels from 1000 to 500 hPa, the hours around the launch and an area around the site),
   from
   `refs/era5/descent-wind/<case>.nc`;
2. cuts the grid points around the site (the bracketing latitudes and longitudes and one more on
   each side where the download holds one, every time and level) and writes them in 64-bit offset netCDF, the conversion the
   format page gives (`drop_vars(["number", "expver"])`, `format="NETCDF3_64BIT"`), under
   `validation/fixtures/weather/era5/descent-wind-<case>.nc`, with the credit in its `comment`;
3. prints a record of the request, both files' SHA-256 and, for a case with a date check, ERA5's
   pressure at the pad on each candidate day with each other day's download's SHA-256.

It stops on a missing download, on a site outside a download's grid, and on a download whose
hours are not the ones requested.

The cuts contain modified Copernicus Climate Change Service information (2026): ERA5 hourly data
on pressure levels (Hersbach et al., 2023, doi:10.24381/cds.bd0915c6), CC BY 4.0.

The download needs a Data Store account and the `cdsapi` package, which the oracle environment
doesn't carry; with `--fetch` the script requests each missing file itself. Run from the
repository root:

    python validation/oracles/netcdf/descent_wind_era5.py [--fetch] \
        > validation/fixtures/weather/descent-wind-era5.json
"""

import hashlib
import json
import os
import sys

import numpy as np
import xarray

DOWNLOADS = "refs/era5/descent-wind"
OUT = "validation/fixtures/weather/era5"
ATTRIBUTION = (
    "Contains modified Copernicus Climate Change Service information 2026 (ERA5 hourly data on "
    "pressure levels, doi:10.24381/cds.bd0915c6, CC BY 4.0), cut from a Climate Data Store "
    "download by validation/oracles/netcdf/descent_wind_era5.py."
)
LEVELS = ["500", "550", "600", "650", "700", "750", "775", "800", "825", "850", "875", "900",
          "925", "950", "975", "1000"]

# Each team log's site (from its GPS log), and the day and hours around its launch, in UTC.
# Hyperion-II has none: it fell too fast for the method to run (the report's row says so).
# A date check reads ERA5's pressure at the pad's height (the GPS log's receiver altitude, taken as
# height above mean sea level) at the GPS log's launch detection, on the GPS log's day and on each
# other candidate day, beside the pressures the team's own flight computers logged on the pad. Each
# other day's download is requested as the case's, with that date. The check reads ERA5 at the
# launch's second; the comparison reads the field of the hour the report's row names.
CASES = [
    {
        "case": "itzamna",
        "site": (33.49817, -99.33435),
        "request": {"year": ["2026"], "month": ["03"], "day": ["29"],
                    "time": ["13:00", "14:00"], "area": [33.75, -99.75, 33.25, -99.0]},
        # Itzamna's GPS log dates its launch 30 March, a day after its file names and its Blue
        # Raven's summary. The pad: the GPS log's 1,362 ft; the launch, 13:47:13 UTC; the
        # pressure, the first in the team's own flight computer's log on the pad
        # (`FLGT0023_TRIMMED.CSV`).
        "pad_check": {"height_m": 415.1, "time": "13:47:13",
                      "logged_pa": {"FLGT0023_TRIMMED.CSV": 97119.0},
                      "other_dates": ["2026-03-30"]},
    },
    {
        "case": "testbed-2",
        "site": (42.70439, -77.19376),
        "request": {"year": ["2026"], "month": ["05"], "day": ["16"],
                    "time": ["18:00", "19:00"], "area": [43.0, -77.5, 42.25, -76.75]},
        # Testbed 2's GPS log dates its launch 16 May 2026. Itzamna's GPS log ran a day ahead, so
        # the day before is checked. Its Blue Raven's summary dates the launch 7 April 2026, the
        # day its firmware was built, whose clock it keeps: not a launch day, and not checked.
        # The pad: the GPS log's 893 ft; the launch, 18:10:42 UTC; the pressures, the first in
        # the Blue Raven's log on the pad (`blue_raven/low_rate.csv`, 0.9663 atm, 97,910.3 Pa)
        # and the team's controls module's before boost (`controls_module/params.csv`, 97.978 kPa).
        "pad_check": {"height_m": 272.2, "time": "18:10:42",
                      "logged_pa": {"blue_raven/low_rate.csv": 97910.3,
                                    "controls_module/params.csv": 97978.0},
                      "other_dates": ["2026-05-15"]},
    },
]


def request(case):
    """The Data Store request for a case."""
    return {
        "product_type": ["reanalysis"],
        "variable": ["geopotential", "temperature", "u_component_of_wind",
                     "v_component_of_wind"],
        "pressure_level": LEVELS,
        "data_format": "netcdf",
        "download_format": "unarchived",
        **case["request"],
    }


def sha256(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def window(values, x):
    """Indices of the two grid values around x and one more on each side, in the file's order."""
    order = np.argsort(values)
    sorted_values = values[order]
    i = int(np.searchsorted(sorted_values, x))
    if i == 0 or i == len(sorted_values):
        raise SystemExit(f"{x} is outside the grid {sorted_values}")
    low, high = max(i - 2, 0), min(i + 2, len(sorted_values))
    return sorted(order[low:high].tolist())


def pad_pressure(ds, site, height_m, when):
    """ERA5's pressure at a height above sea level, Pa, at the site and time: bilinear in
    place, linear in time, and log-linear in pressure between the levels' geopotential heights."""
    at = ds.interp(latitude=site[0], longitude=site[1]).interp(valid_time=np.datetime64(when))
    z = at["z"].values / 9.80665
    p = at["pressure_level"].values * 100.0
    order = np.argsort(z)
    if not (np.all(np.isfinite(z)) and z[order][0] <= height_m <= z[order][-1]):
        raise SystemExit(f"the pad's {height_m} m is outside the levels' heights {z[order]}")
    return float(np.exp(np.interp(height_m, z[order], np.log(p[order]))))


def requested_times(req):
    """The hours a request asks for, as numpy datetimes."""
    return sorted(np.datetime64(f"{y}-{m}-{d}T{t}")
                  for y in req["year"] for m in req["month"] for d in req["day"]
                  for t in req["time"])


def download(path, req, fetch):
    """Open a download, fetching it first with `--fetch`; stop unless its hours are the
    request's (a file of the right area and the wrong day must not pass)."""
    if not os.path.exists(path):
        if not fetch:
            raise SystemExit(f"{path} is missing: run with --fetch")
        import cdsapi

        cdsapi.Client(quiet=True).retrieve("reanalysis-era5-pressure-levels", req, path)
    ds = xarray.open_dataset(path)
    got = sorted(ds["valid_time"].values.astype("datetime64[s]"))
    want = [t.astype("datetime64[s]") for t in requested_times(req)]
    if got != want:
        raise SystemExit(f"{path} holds the hours {got}, not the requested {want}")
    return ds


def main():
    fetch = "--fetch" in sys.argv[1:]
    os.makedirs(DOWNLOADS, exist_ok=True)
    records = []
    for case in CASES:
        source = os.path.join(DOWNLOADS, f"{case['case']}.nc")
        ds = download(source, request(case), fetch)
        lat, lon = case["site"]
        ds = ds.isel(latitude=window(ds["latitude"].values, lat),
                     longitude=window(ds["longitude"].values, lon))
        ds.attrs["comment"] = ATTRIBUTION
        out = os.path.join(OUT, f"descent-wind-{case['case']}.nc")
        ds.drop_vars(["number", "expver"], errors="ignore").to_netcdf(
            out, format="NETCDF3_64BIT")
        check = case.get("pad_check")
        if check:
            r = case["request"]
            day = f"{r['year'][0]}-{r['month'][0]}-{r['day'][0]}"
            paths = {day: source}
            for other in check["other_dates"]:
                y, m, d = other.split("-")
                req = {**request(case), "year": [y], "month": [m], "day": [d]}
                paths[other] = os.path.join(DOWNLOADS, f"{case['case']}-on-{other}.nc")
                download(paths[other], req, fetch)
            check = {
                **check,
                "other_sha256": {other: sha256(paths[other]) for other in check["other_dates"]},
                "era5_pa": {
                    date: round(pad_pressure(xarray.open_dataset(path), case["site"],
                                             check["height_m"], f"{date}T{check['time']}"), 1)
                    for date, path in paths.items()
                },
            }
        records.append({
            "case": case["case"],
            "site": list(case["site"]),
            "request": request(case),
            "download_sha256": sha256(source),
            "cut": out,
            "cut_sha256": sha256(out),
            "latitudes": [float(v) for v in ds["latitude"].values],
            "longitudes": [float(v) for v in ds["longitude"].values],
            "times": [str(v) for v in ds["valid_time"].values],
            **({"pad_check": check} if check else {}),
        })
    json.dump({"script_sha256": sha256(__file__), "attribution": ATTRIBUTION, "cases": records},
              sys.stdout, indent=1)
    print()


if __name__ == "__main__":
    main()
