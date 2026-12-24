/* Flies the request in the file it is given, and prints the flight's main numbers. Its warnings and
 * how far to trust it go to stderr.
 */
#include <stdio.h>
#include <stdlib.h>

#include "hpr.h"

/* A number of the report, by its place there. A flight that never climbs has no apogee, so check. */
static double number(const hpr_flight *flight, const char *pointer)
{
    double value = 0.0;
    if (hpr_flight_number(flight, pointer, &value) != HPR_OK) {
        fprintf(stderr, "the report has no number at %s\n", pointer);
        exit(EXIT_FAILURE);
    }
    return value;
}

int main(int argc, char **argv)
{
    static char request[4000000]; /* all zero bytes, so the text read into it ends in one */
    char *error = NULL, *message = NULL, pointer[64];
    hpr_flight *flight = NULL;
    FILE *file = argc == 2 ? fopen(argv[1], "rb") : NULL;
    size_t length = 0;
    int index;

    if (file == NULL) {
        fprintf(stderr, "usage: fly request.json\n");
        return EXIT_FAILURE;
    }
    length = fread(request, 1, sizeof request, file);
    fclose(file);
    if (length == sizeof request) {
        fprintf(stderr, "the request is longer than this program reads\n");
        return EXIT_FAILURE;
    }

    if (hpr_fly(request, NULL, NULL, &flight, &error) != HPR_OK) {
        fprintf(stderr, "it didn't fly: %s\n", error);
        hpr_string_free(error);
        return EXIT_FAILURE;
    }

    printf("Apogee:    %.1f m above the pad at %.2f s\n",
           number(flight, "/summary/apogee/gain_m"),
           number(flight, "/summary/apogee/time_s"));
    printf("Top speed: %.0f m/s (Mach %.2f)\n", number(flight, "/summary/max_speed_m_s/value"),
           number(flight, "/summary/max_mach/value"));
    printf("Landing:   %.0f m from the pad at %.1f m/s\n",
           number(flight, "/summary/landing/distance_m"),
           number(flight, "/summary/landing/ground_hit_speed_m_s"));

    for (index = 0;; index++) {
        snprintf(pointer, sizeof pointer, "/warnings/%d/message", index);
        if (hpr_flight_text(flight, pointer, &message) != HPR_OK) {
            break;
        }
        fprintf(stderr, "\nWarning: %s\n", message);
        hpr_string_free(message);
    }
    if (hpr_flight_text(flight, "/trust", &message) == HPR_OK) {
        fprintf(stderr, "\n%s\n", message);
        hpr_string_free(message);
    }
    hpr_flight_free(flight);
    return EXIT_SUCCESS;
}
