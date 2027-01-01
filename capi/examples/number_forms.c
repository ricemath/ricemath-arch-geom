/* The number forms of the C library: f32, ratio and int64_t. */
#include <stdio.h>
#include "ricemath_archgeom.h"

int main(void) {
    float narrow = 0.0f;
    double angle = 0.0;
    rm_ratio volume = {0, 1};
    rm_ratio ten = {10, 1};
    rm_ratio sixteen = {16, 1};
    rm_ratio twenty = {20, 1};
    double rounded = 0.0;
    rm_ratio half = {1, 2};
    int32_t code;

    code = rm_archgeom_pitch_angle_f32(6.0f, 12.0f, &narrow, NULL);
    printf("f32: code %d, angle %.6f\n", (int)code, (double)narrow);
    code = rm_archgeom_pitch_angle_ratio((rm_ratio){6, 1}, (rm_ratio){12, 1}, &angle, NULL);
    printf("ratio: code %d, angle %.6f\n", (int)code, angle);
    code = rm_archgeom_average_end_area_volume_ratio(ten, sixteen, twenty, &volume, NULL);
    printf("ratio, exact: code %d, volume %lld/%lld\n", (int)code, (long long)volume.num,
           (long long)volume.den);
    code = rm_archgeom_average_end_area_volume_i64(10, 16, 20, &volume, NULL);
    printf("i64, exact: code %d, volume %lld/%lld\n", (int)code, (long long)volume.num,
           (long long)volume.den);
    code = rm_archgeom_slope_factor_i64(9007199254740993, &rounded, NULL);
    printf("i64, 2^53 + 1: kind %d\n", (int)(code & 255));
    code = rm_archgeom_slope_factor_ratio((rm_ratio){1, 0}, &rounded, NULL);
    printf("ratio, denominator 0: kind %d\n", (int)(code & 255));
    code = rm_archgeom_slope_factor_ratio(half, &rounded, NULL);
    printf("ratio, 1/2: code %d, factor %.6f\n", (int)code, rounded);
    return 0;
}
