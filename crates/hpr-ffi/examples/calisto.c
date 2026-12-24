/* Flies RocketPy's example rocket, Calisto, from C, and holds the flight to RocketPy's own numbers.
 *
 *     cc crates/hpr-ffi/examples/calisto.c -I crates/hpr-ffi/include -L target/release -lhpr_ffi -lm -o calisto
 *     ./calisto crates/hpr-ffi/examples/calisto.json
 *
 * The request, calisto.json, is the flight the validation suite flies: RocketPy's rocket, motor,
 * site, wind, rail and parachutes, and one drag coefficient, 0.5, that both programs fly. RocketPy's
 * numbers and the bound on each difference are the suite's (https://hpr.fusionspace.co/accuracy.html).
 */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "hpr.h"

/* RocketPy measures heights from where the rocket's center of mass without propellant starts, and
 * HPR Sim from the ground. On the rail that point stands this far up, m: the request opens the main
 * parachute at 800 m plus this, where RocketPy opens it at 800 m. */
#define START_M 1.250

/* One number of the flight against RocketPy's: `bound` is the largest difference the validation
 * suite allows, as a share of RocketPy's number. */
struct metric {
    const char *name;
    double rocketpy;
    double bound;
};

static const struct metric METRICS[] = {
    {"apogee_agl_m", 2612.2204400257747, 0.0035},
    {"apogee_time_s", 22.854843739668524, 0.01},
    {"max_mach", 0.7329447401733635, 0.01},
    {"max_acceleration_m_s2", 112.23574342026174, 0.01},
    {"burnout_altitude_agl_m", 684.1002949297895, 0.002},
    {"burnout_speed_m_s", 235.6031214783624, 0.002},
    {"flight_time_s", 260.53470228854076, 0.03},
    {"impact_speed_m_s", 5.456019564836975, 0.001},
};
enum { METRIC_COUNT = sizeof METRICS / sizeof METRICS[0] };

/* What `watch` keeps between rows. */
struct watched {
    size_t time_column;
    size_t height_column;
    double passed_1000_m_s;
};

/* Called with each row of the recording while the flight runs. */
static int32_t watch(const double *row, size_t count, void *user_data)
{
    struct watched *watched = user_data;
    (void)count;
    if (watched->passed_1000_m_s < 0.0 && row[watched->height_column] > 1000.0) {
        watched->passed_1000_m_s = row[watched->time_column];
    }
    return 0; /* anything else would stop the flight */
}

static char *read_file(const char *path)
{
    char *text = NULL;
    long size = -1;
    FILE *file = fopen(path, "rb");
    if (file == NULL) {
        return NULL;
    }
    if (fseek(file, 0, SEEK_END) == 0) {
        size = ftell(file);
    }
    if (size >= 0 && fseek(file, 0, SEEK_SET) == 0) {
        text = malloc((size_t)size + 1);
    }
    if (text != NULL) {
        text[fread(text, 1, (size_t)size, file)] = '\0';
    }
    fclose(file);
    return text;
}

/* A number of the report, which must be there. */
static double number(const hpr_flight *flight, const char *pointer)
{
    double value = 0.0;
    if (hpr_flight_number(flight, pointer, &value) != HPR_OK) {
        fprintf(stderr, "the report has no number at %s\n", pointer);
        exit(EXIT_FAILURE);
    }
    return value;
}

/* The place in the report's `events` of the first event of a kind. */
static int event(const hpr_flight *flight, const char *kind)
{
    char pointer[64];
    char *found = NULL;
    int index = 0;
    for (;; index++) {
        int same;
        snprintf(pointer, sizeof pointer, "/events/%d/kind", index);
        if (hpr_flight_text(flight, pointer, &found) != HPR_OK) {
            fprintf(stderr, "the flight has no %s\n", kind);
            exit(EXIT_FAILURE);
        }
        same = strcmp(found, kind) == 0;
        hpr_string_free(found);
        if (same) {
            return index;
        }
    }
}

/* A column of the recording, which must be there. */
static const double *column(const hpr_flight *flight, const char *name)
{
    const double *values = hpr_flight_column(flight, name);
    if (values == NULL) {
        fprintf(stderr, "the recording has no %s\n", name);
        exit(EXIT_FAILURE);
    }
    return values;
}

static size_t column_index(const char *name)
{
    size_t index;
    for (index = 0; index < hpr_column_count(); index++) {
        if (strcmp(hpr_column_name(index), name) == 0) {
            return index;
        }
    }
    fprintf(stderr, "no column is called %s\n", name);
    exit(EXIT_FAILURE);
}

/* Measures the flight as RocketPy defines each number, in the order of METRICS. The greatest
 * acceleration is each program's own peak, whenever it comes: at 0.05 s here, on the rail, and at
 * 1.57 s in RocketPy. */
static void measure(const hpr_flight *flight, double measured[METRIC_COUNT])
{
    const double *time = column(flight, "time_s");
    const double *height = column(flight, "height_above_ground_m");
    const double *climb = column(flight, "vertical_speed_m_s");
    size_t rows = hpr_flight_row_count(flight), row = rows - 1;
    double share, east, north, up;
    char pointer[64];
    int burnout = event(flight, "burnout");

    measured[0] = number(flight, "/summary/apogee/height_above_ground_m") - START_M;
    measured[1] = number(flight, "/summary/apogee/time_s");
    measured[2] = number(flight, "/summary/max_mach/value");
    measured[3] = number(flight, "/summary/max_acceleration_m_s2/value");

    snprintf(pointer, sizeof pointer, "/events/%d/height_above_ground_m", burnout);
    measured[4] = number(flight, pointer) - START_M;
    snprintf(pointer, sizeof pointer, "/events/%d/cg_velocity_enu_m_s/0", burnout);
    east = number(flight, pointer);
    snprintf(pointer, sizeof pointer, "/events/%d/cg_velocity_enu_m_s/1", burnout);
    north = number(flight, pointer);
    snprintf(pointer, sizeof pointer, "/events/%d/cg_velocity_enu_m_s/2", burnout);
    up = number(flight, pointer);
    measured[5] = sqrt(east * east + north * north + up * up);

    /* RocketPy's flight ends where that point is back at its start: between the last row above
     * START_M and the row after it. */
    while (row > 0 && height[row] <= START_M) {
        row--;
    }
    if (row + 1 >= rows) {
        fprintf(stderr, "the flight never came back down\n");
        exit(EXIT_FAILURE);
    }
    share = (height[row] - START_M) / (height[row] - height[row + 1]);
    measured[6] = time[row] + share * (time[row + 1] - time[row]);
    measured[7] = -(climb[row] + share * (climb[row + 1] - climb[row]));
}

int main(int argc, char **argv)
{
    struct watched watched = {0, 0, -1.0};
    double measured[METRIC_COUNT];
    hpr_flight *flight = NULL;
    char *request, *error = NULL, *text = NULL;
    char pointer[64];
    int32_t status;
    int index, within = 1;

    if (hpr_abi_version() != HPR_ABI_VERSION) {
        fprintf(stderr, "this program was built for another version of the library\n");
        return EXIT_FAILURE;
    }
    request = argc == 2 ? read_file(argv[1]) : NULL;
    if (request == NULL) {
        fprintf(stderr, "usage: calisto calisto.json\n");
        return EXIT_FAILURE;
    }

    watched.time_column = column_index("time_s");
    watched.height_column = column_index("height_above_ground_m");
    status = hpr_fly(request, watch, &watched, &flight, &error);
    free(request);
    if (status != HPR_OK) {
        fprintf(stderr, "it didn't fly (%d): %s\n", (int)status, error ? error : "");
        hpr_string_free(error);
        return EXIT_FAILURE;
    }

    printf("Climbed past 1000 m at %.2f s.\n\n", watched.passed_1000_m_s);
    printf("%-24s%10s%10s%12s%9s\n", "metric", "HPR Sim", "RocketPy", "difference", "allowed");
    measure(flight, measured);
    for (index = 0; index < METRIC_COUNT; index++) {
        const struct metric *metric = &METRICS[index];
        double difference = (measured[index] - metric->rocketpy) / metric->rocketpy;
        /* Written so that a number that isn't one fails. */
        if (!(fabs(difference) <= metric->bound)) {
            within = 0;
        }
        /* Five figures: more, and a platform's own rounding could show in the last. */
        printf("%-24s%#10.5g%#10.5g%+11.2f%%%8.2f%%\n", metric->name, measured[index],
               metric->rocketpy, 100.0 * difference, 100.0 * metric->bound);
    }
    printf("\nEvery difference is within its bound: %s\n", within ? "yes" : "no");

    /* Where the flight's numbers deserve less trust. A program that shows the numbers shows these
     * beside them; here they go to stderr, so the table stands alone. */
    for (index = 0;; index++) {
        snprintf(pointer, sizeof pointer, "/warnings/%d/message", index);
        if (hpr_flight_text(flight, pointer, &text) != HPR_OK) {
            break;
        }
        fprintf(stderr, "warning: %s\n", text);
        hpr_string_free(text);
    }
    if (hpr_flight_text(flight, "/trust", &text) == HPR_OK) {
        fprintf(stderr, "%s\n", text);
        hpr_string_free(text);
    }
    hpr_flight_free(flight);
    return within ? EXIT_SUCCESS : EXIT_FAILURE;
}
