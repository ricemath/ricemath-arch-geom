/* One call table for one precision. Included twice by archgeom.c with T, F, SR and DISPATCH
 * set for double and for float. The numbers are the call numbers of the replay records. */
static int DISPATCH(int id, const double *in, size_t n, double *out, size_t *nout,
                    rm_archgeom_error_detail *d)
{
    T *a = (T *)R_alloc(n + 1U, sizeof(T));
    T s = 0;
    int st = 0;
    size_t i;
    for (i = 0; i < n; i++) {
        a[i] = (T)in[i];
    }
    *nout = 0;
    switch (id) {
    case 0: NEED(2); st = F(pitch_angle)(a[0], a[1], &s, d); ONE(s); break;
    case 1: NEED(1); st = F(pitch_from_angle)(a[0], &s, d); ONE(s); break;
    case 2: NEED(1); st = F(slope_factor)(a[0], &s, d); ONE(s); break;
    case 3: NEED(2); st = F(rafter_length)(a[0], a[1], &s, d); ONE(s); break;
    case 4: {
        SR(hip_valley_result) r;
        NEED(3);
        st = F(hip_valley)(a[0], a[1], a[2], &r, d);
        if (st == 0) { HIPV(r); }
        break;
    }
    case 5: NEED(2); st = F(roof_surface_area)(a[0], a[1], &s, d); ONE(s); break;
    case 6: NEED(2); st = F(gable_end_area)(a[0], a[1], &s, d); ONE(s); break;
    case 7: NEED(4); st = F(prismoidal_volume)(a[0], a[1], a[2], a[3], &s, d); ONE(s); break;
    case 8: NEED(3); st = F(average_end_area_volume)(a[0], a[1], a[2], &s, d); ONE(s); break;
    case 9: NEED(3); st = F(frustum_volume)(a[0], a[1], a[2], &s, d); ONE(s); break;
    case 10: NEED(3); st = F(cone_frustum_volume)(a[0], a[1], a[2], &s, d); ONE(s); break;
    case 11: NEED(2); st = F(spherical_cap_volume)(a[0], a[1], &s, d); ONE(s); break;
    case 12:
    case 13: {
        SR(arc_segment) r;
        NEED(2);
        st = id == 12 ? F(arc_from_chord_rise)(a[0], a[1], &r, d)
                      : F(arc_from_radius_angle)(a[0], a[1], &r, d);
        if (st == 0) {
            out[0] = r.radius; out[1] = r.angle; out[2] = r.chord;
            out[3] = r.rise; out[4] = r.arc_length; out[5] = r.area;
            *nout = 6;
        }
        break;
    }
    case 14: {
        SR(stair_layout_result) r;
        NEED(3);
        st = F(stair_layout)(a[0], a[1], a[2], &r, d);
        if (st == 0) {
            out[0] = (double)r.risers; out[1] = r.riser; out[2] = (double)r.treads;
            out[3] = r.total_run; out[4] = r.angle; out[5] = r.nosing_line;
            out[6] = r.step_sum;
            *nout = 7;
        }
        break;
    }
    case 15: {
        SR(stair_limits) lim;
        rm_archgeom_stair_check_result r;
        NEED(8);
        lim.riser_min = a[2]; lim.riser_max = a[3]; lim.tread_min = a[4];
        lim.tread_max = a[5]; lim.step_sum_min = a[6]; lim.step_sum_max = a[7];
        st = F(stair_check)(a[0], a[1], &lim, &r, d);
        if (st == 0) {
            out[0] = r.riser_ok; out[1] = r.tread_ok; out[2] = r.step_sum_ok;
            out[3] = r.all_ok;
            *nout = 4;
        }
        break;
    }
    case 16: {
        SR(ramp_layout_result) r;
        NEED(4);
        st = F(ramp_layout)(a[0], a[1], a[2], a[3], &r, d);
        if (st == 0) {
            out[0] = (double)r.runs; out[1] = r.run_rise; out[2] = r.run_length;
            out[3] = r.slope_length; out[4] = r.total_length; out[5] = r.angle;
            *nout = 6;
        }
        break;
    }
    case 17: {
        rm_archgeom_ramp_check_result r;
        NEED(4);
        st = F(ramp_check)(a[0], a[1], a[2], a[3], &r, d);
        if (st == 0) {
            out[0] = r.slope_ok; out[1] = r.rise_ok; out[2] = r.all_ok;
            *nout = 3;
        }
        break;
    }
    case 18: {
        SR(polygon_props_result) r;
        if (n % 2U != 0U) { return -1; }
        st = F(polygon_props)(a, n / 2U, &r, d);
        if (st == 0) { POLY(r); }
        break;
    }
    case 19:
        if (n < 3U || (n - 3U) % 2U != 0U) { return -1; }
        st = F(polygon_volume_under_plane)(a + 3, (n - 3U) / 2U, a[0], a[1], a[2], &s, d);
        ONE(s);
        break;
    case 20: {
        SR(shadow_angles_result) r;
        NEED(3);
        st = F(shadow_angles)(a[0], a[1], a[2], &r, d);
        if (st == 0) {
            out[0] = r.horizontal; out[1] = r.vertical; out[2] = r.facing;
            *nout = 3;
        }
        break;
    }
    case 21: NEED(4); st = F(overhang_shade)(a[0], a[1], a[2], a[3], &s, d); ONE(s); break;
    case 22: NEED(4); st = F(overhang_projection)(a[0], a[1], a[2], a[3], &s, d); ONE(s); break;
    case 23: NEED(4); st = F(fin_shade)(a[0], a[1], a[2], a[3], &s, d); ONE(s); break;
    case 24: {
        /* Flat input: a ring count, then that many x,y pairs; first ring outer, rest holes. */
        SR(polygon_props_result) r;
        const T **rings = (const T **)R_alloc(n + 1U, sizeof(const T *));
        size_t *lens = (size_t *)R_alloc(n + 1U, sizeof(size_t));
        size_t pos = 0, count = 0;
        while (pos < n) {
            double c = in[pos];
            if (c < 0.0 || c != floor(c) || 2.0 * c > (double)(n - pos - 1U)) { return -1; }
            rings[count] = a + pos + 1U;
            lens[count] = (size_t)c;
            pos += 1U + 2U * (size_t)c;
            count++;
        }
        if (count == 0U) { return -1; }
        st = F(polygon_with_holes_props)(rings[0], lens[0], rings + 1, lens + 1, count - 1U,
                                         &r, d);
        if (st == 0) { POLY(r); }
        break;
    }
    case 25: {
        SR(curved_ramp_slopes_result) r;
        NEED(4);
        st = F(curved_ramp_slopes)(a[0], a[1], a[2], a[3], &r, d);
        if (st == 0) {
            out[0] = r.inner; out[1] = r.centre; out[2] = r.outer;
            out[3] = r.centre_length;
            *nout = 4;
        }
        break;
    }
    case 26: NEED(2); st = F(resultant_slope)(a[0], a[1], &s, d); ONE(s); break;
    case 27: {
        SR(hip_valley_result) r;
        NEED(4);
        st = F(hip_valley_at_corner)(a[0], a[1], a[2], a[3], &r, d);
        if (st == 0) { HIPV(r); }
        break;
    }
    case 28: {
        SR(finite_overhang) ov;
        NEED(8);
        ov.projection = a[0]; ov.gap = a[1]; ov.left = a[2]; ov.right = a[3];
        st = F(finite_overhang_shade)(&ov, a[4], a[5], a[6], a[7], &s, d);
        ONE(s);
        break;
    }
    case 29: {
        SR(spiral_stair_layout_result) r;
        NEED(4);
        st = F(spiral_stair_layout)(a[0], a[1], a[2], a[3], &r, d);
        if (st == 0) {
            out[0] = (double)r.risers; out[1] = r.riser; out[2] = (double)r.treads;
            out[3] = r.tread_angle; out[4] = r.walkline_tread; out[5] = r.walkline_angle;
            out[6] = r.rise_per_turn;
            *nout = 7;
        }
        break;
    }
    case 30: {
        /* Flat input: columns, dx, dy, datum, then the heights. */
        if (n < 4U || in[0] < 0.0 || in[0] != floor(in[0]) || in[0] > 4294967295.0) {
            return -1;
        }
        st = F(grid_volume)(a + 4, n - 4U, (size_t)in[0], a[1], a[2], a[3], &s, d);
        ONE(s);
        break;
    }
    case 31:
        NEED(9);
        st = F(truncated_prism_volume)(a, a + 6, &s, d);
        ONE(s);
        break;
    case 32: {
        NEED(4);
        SR(winder_tread_result) r;
        st = F(winder_tread)(a[0], a[1], a[2], a[3], &r, d);
        if (st == 0) {
            out[0] = r.narrow_width;
            out[1] = r.walkline_width;
            out[2] = r.wide_width;
            out[3] = r.area;
            *nout = 4;
        }
        break;
    }
    case 33: {
        NEED(4);
        SR(flight_clearance_result) r;
        st = F(flight_clear_height)(a[0], a[1], a[2], a[3], &r, d);
        if (st == 0) {
            out[0] = r.vertical;
            out[1] = r.normal;
            *nout = 2;
        }
        break;
    }
    case 34: {
        NEED(4);
        st = F(winder_clear_height)(a[0], a[1], a[2], a[3], &s, d); ONE(s);
        break;
    }
    case 35: {
        NEED(4);
        st = F(headroom_opening_start)(a[0], a[1], a[2], a[3], &s, d); ONE(s);
        break;
    }
    case 36: {
        NEED(5);
        SR(landing_layout_result) r;
        st = F(stair_landings)(a[0], a[1], a[2], a[3], a[4], &r, d);
        if (st == 0) {
            out[0] = r.risers;
            out[1] = r.flights;
            out[2] = r.landings;
            out[3] = r.risers_longest;
            out[4] = r.risers_shortest;
            out[5] = r.riser;
            out[6] = r.landing_height;
            out[7] = r.total_run;
            *nout = 8;
        }
        break;
    }
    case 37: {
        NEED(2);
        SR(rafter_cuts_result) r;
        st = F(rafter_cuts)(a[0], a[1], &r, d);
        if (st == 0) {
            out[0] = r.backing_a;
            out[1] = r.backing_b;
            out[2] = r.side_cut_a;
            out[3] = r.side_cut_b;
            *nout = 4;
        }
        break;
    }
    case 38: {
        NEED(4); SR(rafter_group) groups[1024]; size_t written = 0;
        st = F(hip_roof_framing)(a[0],a[1],a[2],a[3],groups,1024,&written,d);
        if (st == 0) {
            for (i=0; i<written; i++) { out[3*i]=groups[i].kind; out[3*i+1]=groups[i].count; out[3*i+2]=groups[i].length; }
            *nout=3*written;
        }
        break;
    }
    case 39: {
        NEED(9); SR(finite_overhang) plate = {a[0],a[1],a[2],a[3]};
        st = F(overhang_fins_shade)(&plate,a[4],a[5],a[6],a[7],a[8],&s,d); ONE(s); break;
    }
    case 40: {
        NEED(13);
        if (!isfinite(in[9]) || !isfinite(in[10]) || in[9]<0 || in[10]<0 || in[9]>4294967295.0 || in[10]>4294967295.0 || floor(in[9])!=in[9] || floor(in[10])!=in[10]) { return -1; }
        uint32_t columns=(uint32_t)in[9]; uint32_t rows=(uint32_t)in[10];
        uint64_t count=(uint64_t)columns*rows;
        if (count>8191) { return -1; }
        SR(finite_overhang) plate={a[0],a[1],a[2],a[3]};
        SR(window_grid) grid={a[5],a[6],a[7],a[8],columns,rows};
        T cells[8192];
        st=F(window_grid_shade)(&plate,a[4],&grid,a[11],a[12],cells,(size_t)count,&s,d);
        if (st==0) { for(i=0;i<count;i++) {out[i]=cells[i];} out[count]=s; *nout=(size_t)count+1; }
        break;
    }
    case 41: { /* polygon_clip_half_plane: line start x y, line end x y, then the ring */
        size_t nv, cap, k, got = 0;
        T *o;
        if (n < 10U || (n - 4U) % 2U != 0U) { return -1; }
        nv = (n - 4U) / 2U; cap = nv + 2U;
        if (2U * cap > 8191U) { return -1; }
        o = (T *)R_alloc(2U * cap, sizeof(T));
        st = F(polygon_clip_half_plane)(a + 4, nv, a, a + 2, o, cap, &got, d);
        if (st == 0 && got <= cap) { for (k = 0; k < 2U * got; k++) { out[k] = o[k]; } *nout = 2U * got; }
        break;
    }
    case 42: { /* polygon_clip_convex: ring number count, ring, then the clip ring */
        size_t na, nb, cap, k, got = 0;
        T *o, *sa, *sb;
        if (n < 13U || in[0] != floor(in[0]) || in[0] < 6.0 || in[0] > (double)(n - 7U)) { return -1; }
        na = (size_t)in[0]; nb = n - 1U - na;
        if (na % 2U != 0U || nb % 2U != 0U || nb < 6U) { return -1; }
        na /= 2U; nb /= 2U; cap = na + nb + 2U;
        if (2U * cap > 8191U) { return -1; }
        o = (T *)R_alloc(2U * cap, sizeof(T));
        sa = (T *)R_alloc(2U * cap, sizeof(T));
        sb = (T *)R_alloc(2U * cap, sizeof(T));
        st = F(polygon_clip_convex)(a + 1, na, a + 1 + 2U * na, nb, o, cap, sa, cap, sb, cap, &got, d);
        if (st == 0 && got <= cap) { for (k = 0; k < 2U * got; k++) { out[k] = o[k]; } *nout = 2U * got; }
        break;
    }
    case 43: { /* polygon_offset: distance, miter limit, then the ring */
        size_t nv, cap, k, got = 0;
        T *o;
        if (n < 8U || (n - 2U) % 2U != 0U) { return -1; }
        nv = (n - 2U) / 2U; cap = 2U * nv;
        if (2U * cap > 8191U) { return -1; }
        o = (T *)R_alloc(2U * cap, sizeof(T));
        st = F(polygon_offset)(a + 2, nv, a[0], a[1], o, cap, &got, d);
        if (st == 0 && got <= cap) { for (k = 0; k < 2U * got; k++) { out[k] = o[k]; } *nout = 2U * got; }
        break;
    }
    case 44: { /* polygon_triangulate: the ring; gives 0-based index triples */
        size_t nv, k, got = 0;
        size_t *o, *sc;
        if (n < 6U || n % 2U != 0U) { return -1; }
        nv = n / 2U;
        if (3U * nv > 8191U) { return -1; }
        o = (size_t *)R_alloc(3U * nv, sizeof(size_t));
        sc = (size_t *)R_alloc(nv, sizeof(size_t));
        st = F(polygon_triangulate)(a, nv, o, nv - 2U, sc, nv, &got, d);
        if (st == 0 && got <= nv - 2U) { for (k = 0; k < 3U * got; k++) { out[k] = (double)o[k]; } *nout = 3U * got; }
        break;
    }
    case 45: {
        SR(roof_areas_result) r;
        NEED(5);
        if (!R_FINITE(a[0]) || (a[0] != 0 && a[0] != 1)) { error("kind must be 0 or 1"); }
        st = F(roof_areas)((int32_t)a[0], a[1], a[2], a[3], a[4], &r, d);
        if (st == 0) {
            out[0] = r.plan_area; out[1] = r.roof_area; out[2] = r.eave_length;
            out[3] = r.ridge_length; out[4] = r.rake_length; out[5] = r.hip_length;
            out[6] = r.gable_wall_area; out[7] = r.rise; out[8] = r.rafter_length;
            *nout = 9;
        }
        break;
    }
    case 46: {
        SR(stair_design_result) r;
        SR(stair_limits) limits;
        NEED(11);
        limits = (SR(stair_limits)){a[3], a[4], a[5], a[6], a[7], a[8]};
        st = F(stair_design)(a[0], a[1], a[2], &limits, a[9], a[10], &r, d);
        if (st == 0) {
            out[0] = r.risers; out[1] = r.riser; out[2] = r.treads;
            out[3] = r.total_run; out[4] = r.angle; out[5] = r.nosing_line;
            out[6] = r.step_sum; out[7] = r.riser_ok; out[8] = r.tread_ok;
            out[9] = r.step_sum_ok; out[10] = r.all_ok;
            out[11] = r.opening_start; out[12] = r.has_opening_start;
            *nout = 13;
        }
        break;
    }
    default:
        return -1;
    }
    return st;
}
