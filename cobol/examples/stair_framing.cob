       identification division.
       program-id. stair-framing-example.
       data division.
       working-storage section.
       COPY "rm-archgeom-error-detail.cpy" REPLACING ==:P:== BY ==DETAIL-REC==.
       COPY "rm-archgeom-finite-overhang.cpy" REPLACING ==:P:== BY ==S-FINITE-OVERHANG==.
       COPY "rm-archgeom-winder-tread-result.cpy" REPLACING ==:P:== BY ==S-WINDER-TREAD-RESULT==.
       COPY "rm-archgeom-flight-clearance-result.cpy" REPLACING ==:P:== BY ==S-FLIGHT-CLEARANCE-RESULT==.
       COPY "rm-archgeom-landing-layout-result.cpy" REPLACING ==:P:== BY ==S-LANDING-LAYOUT-RESULT==.
       COPY "rm-archgeom-rafter-cuts-result.cpy" REPLACING ==:P:== BY ==S-RAFTER-CUTS-RESULT==.
       COPY "rm-archgeom-window-grid.cpy" REPLACING ==:P:== BY ==S-WINDOW-GRID==.
       01 A-TAB.
           05 A-ENT OCCURS 1100.
               10 A-RAW PIC X(8).
               10 A-VAL REDEFINES A-RAW COMP-2.
       01 G-TAB.
           05 G-ENT OCCURS 8192.
               10 G-RAW PIC X(8).
               10 G-VAL REDEFINES G-RAW COMP-2.
       01 GROUP-BUFFER-D.
           05 GROUP-D OCCURS 1024.
               10 GROUP-KIND-D PIC 9(9) COMP-5.
               10 GROUP-COUNT-D PIC 9(9) COMP-5.
               10 GROUP-LENGTH-D COMP-2.
       01 CELL-BUFFER-D.
           05 CELL-D COMP-2 OCCURS 8192.
       01 OUT-D COMP-2.
       01 SZ-1 PIC 9(18) COMP-5.
       01 SZ-2 PIC 9(18) COMP-5.
       01 CODE-V PIC S9(9) COMP-5.
       01 GCOUNT PIC 9(9) COMP-5.
       01 K PIC 9(9) COMP-5.
       01 B PIC 9(9) COMP-5.
       01 ROWS PIC 9(9) COMP-5 VALUE 0.
       01 TOTAL PIC S9(9) COMP-5 VALUE -1.
       01 DOC-NUM PIC -(12)9.999999.
       01 DOC-LABEL PIC X(32).
       procedure division.
       MAIN-DOC.
           INITIALIZE A-TAB
           MOVE 0 TO GCOUNT
           MOVE 1 TO A-VAL(1)
           MOVE 1 TO A-VAL(2)
           MOVE 3 TO A-VAL(3)
           MOVE 1.5 TO A-VAL(4)
           PERFORM CASE-32-F64
           MOVE "winder_tread" TO DOC-LABEL
           PERFORM SHOW-RESULT
           INITIALIZE A-TAB
           MOVE 0 TO GCOUNT
           MOVE 3 TO A-VAL(1)
           MOVE 4 TO A-VAL(2)
           MOVE 2 TO A-VAL(3)
           MOVE 5 TO A-VAL(4)
           PERFORM CASE-33-F64
           MOVE "flight_clear_height" TO DOC-LABEL
           PERFORM SHOW-RESULT
           INITIALIZE A-TAB
           MOVE 0 TO GCOUNT
           MOVE 2 TO A-VAL(1)
           MOVE 3 TO A-VAL(2)
           MOVE 1 TO A-VAL(3)
           MOVE 5 TO A-VAL(4)
           PERFORM CASE-34-F64
           MOVE "winder_clear_height" TO DOC-LABEL
           PERFORM SHOW-RESULT
           INITIALIZE A-TAB
           MOVE 0 TO GCOUNT
           MOVE 3 TO A-VAL(1)
           MOVE 4 TO A-VAL(2)
           MOVE 5 TO A-VAL(3)
           MOVE 2 TO A-VAL(4)
           PERFORM CASE-35-F64
           MOVE "headroom_opening_start" TO DOC-LABEL
           PERFORM SHOW-RESULT
           INITIALIZE A-TAB
           MOVE 0 TO GCOUNT
           MOVE 3 TO A-VAL(1)
           MOVE 0.2 TO A-VAL(2)
           MOVE 1.6 TO A-VAL(3)
           MOVE 0.3 TO A-VAL(4)
           MOVE 1 TO A-VAL(5)
           PERFORM CASE-36-F64
           MOVE "stair_landings" TO DOC-LABEL
           PERFORM SHOW-RESULT
           INITIALIZE A-TAB
           MOVE 0 TO GCOUNT
           MOVE 0.5 TO A-VAL(1)
           MOVE 0.75 TO A-VAL(2)
           PERFORM CASE-37-F64
           MOVE "rafter_cuts" TO DOC-LABEL
           PERFORM SHOW-RESULT
           INITIALIZE A-TAB
           MOVE 0 TO GCOUNT
           MOVE 10 TO A-VAL(1)
           MOVE 6 TO A-VAL(2)
           MOVE 0.75 TO A-VAL(3)
           MOVE 2 TO A-VAL(4)
           PERFORM CASE-38-F64
           MOVE "hip_roof_framing" TO DOC-LABEL
           PERFORM SHOW-RESULT
           INITIALIZE A-TAB
           MOVE 0 TO GCOUNT
           MOVE 1 TO A-VAL(1)
           MOVE 0 TO A-VAL(2)
           MOVE 0 TO A-VAL(3)
           MOVE 0 TO A-VAL(4)
           MOVE 0.5 TO A-VAL(5)
           MOVE 2 TO A-VAL(6)
           MOVE 3 TO A-VAL(7)
           MOVE 0.5 TO A-VAL(8)
           MOVE 0.2 TO A-VAL(9)
           PERFORM CASE-39-F64
           MOVE "overhang_fins_shade" TO DOC-LABEL
           PERFORM SHOW-RESULT
           INITIALIZE A-TAB
           MOVE 0 TO GCOUNT
           MOVE 1 TO A-VAL(1)
           MOVE 0 TO A-VAL(2)
           MOVE 0 TO A-VAL(3)
           MOVE 0 TO A-VAL(4)
           MOVE 0.5 TO A-VAL(5)
           MOVE 2 TO A-VAL(6)
           MOVE 3 TO A-VAL(7)
           MOVE 0.2 TO A-VAL(8)
           MOVE 0.2 TO A-VAL(9)
           MOVE 2 TO A-VAL(10)
           MOVE 1 TO A-VAL(11)
           MOVE 0.5 TO A-VAL(12)
           MOVE 0.2 TO A-VAL(13)
           PERFORM CASE-40-F64
           MOVE "window_grid_shade" TO DOC-LABEL
           PERFORM SHOW-RESULT
           MOVE 0 TO RETURN-CODE
           STOP RUN.
       CASE-32-F64.
           CALL STATIC "rm_archgeom_winder_tread" USING
               BY VALUE A-VAL(1)
               BY VALUE A-VAL(2)
               BY VALUE A-VAL(3)
               BY VALUE A-VAL(4)
               BY REFERENCE S-WINDER-TREAD-RESULT
               BY REFERENCE DETAIL-REC
               RETURNING CODE-V
           IF CODE-V = 0
               ADD 1 TO GCOUNT
               MOVE S-WINDER-TREAD-RESULT-NARROW-WIDTH TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-WINDER-TREAD-RESULT-WALKLINE-WIDTH TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-WINDER-TREAD-RESULT-WIDE-WIDTH TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-WINDER-TREAD-RESULT-AREA TO G-VAL(GCOUNT)
           END-IF
           .
       CASE-33-F64.
           CALL STATIC "rm_archgeom_flight_clear_height" USING
               BY VALUE A-VAL(1)
               BY VALUE A-VAL(2)
               BY VALUE A-VAL(3)
               BY VALUE A-VAL(4)
               BY REFERENCE S-FLIGHT-CLEARANCE-RESULT
               BY REFERENCE DETAIL-REC
               RETURNING CODE-V
           IF CODE-V = 0
               ADD 1 TO GCOUNT
               MOVE S-FLIGHT-CLEARANCE-RESULT-VERTICAL TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-FLIGHT-CLEARANCE-RESULT-NORMAL TO G-VAL(GCOUNT)
           END-IF
           .
       CASE-34-F64.
           CALL STATIC "rm_archgeom_winder_clear_height" USING
               BY VALUE A-VAL(1)
               BY VALUE A-VAL(2)
               BY VALUE A-VAL(3)
               BY VALUE A-VAL(4)
               BY REFERENCE OUT-D
               BY REFERENCE DETAIL-REC
               RETURNING CODE-V
           IF CODE-V = 0
               ADD 1 TO GCOUNT
               MOVE OUT-D TO G-VAL(GCOUNT)
           END-IF
           .
       CASE-35-F64.
           CALL STATIC "rm_archgeom_headroom_opening_start" USING
               BY VALUE A-VAL(1)
               BY VALUE A-VAL(2)
               BY VALUE A-VAL(3)
               BY VALUE A-VAL(4)
               BY REFERENCE OUT-D
               BY REFERENCE DETAIL-REC
               RETURNING CODE-V
           IF CODE-V = 0
               ADD 1 TO GCOUNT
               MOVE OUT-D TO G-VAL(GCOUNT)
           END-IF
           .
       CASE-36-F64.
           CALL STATIC "rm_archgeom_stair_landings" USING
               BY VALUE A-VAL(1)
               BY VALUE A-VAL(2)
               BY VALUE A-VAL(3)
               BY VALUE A-VAL(4)
               BY VALUE A-VAL(5)
               BY REFERENCE S-LANDING-LAYOUT-RESULT
               BY REFERENCE DETAIL-REC
               RETURNING CODE-V
           IF CODE-V = 0
               ADD 1 TO GCOUNT
               MOVE S-LANDING-LAYOUT-RESULT-RISERS TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-LANDING-LAYOUT-RESULT-FLIGHTS TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-LANDING-LAYOUT-RESULT-LANDINGS TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-LANDING-LAYOUT-RESULT-RISERS-LONGEST TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-LANDING-LAYOUT-RESULT-RISERS-SHORTEST TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-LANDING-LAYOUT-RESULT-RISER TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-LANDING-LAYOUT-RESULT-LANDING-HEIGHT TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-LANDING-LAYOUT-RESULT-TOTAL-RUN TO G-VAL(GCOUNT)
           END-IF
           .
       CASE-37-F64.
           CALL STATIC "rm_archgeom_rafter_cuts" USING
               BY VALUE A-VAL(1)
               BY VALUE A-VAL(2)
               BY REFERENCE S-RAFTER-CUTS-RESULT
               BY REFERENCE DETAIL-REC
               RETURNING CODE-V
           IF CODE-V = 0
               ADD 1 TO GCOUNT
               MOVE S-RAFTER-CUTS-RESULT-BACKING-A TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-RAFTER-CUTS-RESULT-BACKING-B TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-RAFTER-CUTS-RESULT-SIDE-CUT-A TO G-VAL(GCOUNT)
               ADD 1 TO GCOUNT
               MOVE S-RAFTER-CUTS-RESULT-SIDE-CUT-B TO G-VAL(GCOUNT)
           END-IF
           .
       CASE-38-F64.
           MOVE 1024 TO SZ-1
           MOVE 0 TO SZ-2
           CALL STATIC "rm_archgeom_hip_roof_framing" USING
               BY VALUE A-VAL(1)
               BY VALUE A-VAL(2)
               BY VALUE A-VAL(3)
               BY VALUE A-VAL(4)
               BY REFERENCE GROUP-BUFFER-D
               BY VALUE SZ-1
               BY REFERENCE SZ-2
               BY REFERENCE DETAIL-REC
               RETURNING CODE-V
           IF CODE-V = 0
               PERFORM VARYING B FROM 1 BY 1 UNTIL B > SZ-2
                   ADD 1 TO GCOUNT
                   MOVE GROUP-KIND-D(B)
                       TO G-VAL(GCOUNT)
                   ADD 1 TO GCOUNT
                   MOVE GROUP-COUNT-D(B)
                       TO G-VAL(GCOUNT)
                   ADD 1 TO GCOUNT
                   MOVE GROUP-LENGTH-D(B)
                       TO G-VAL(GCOUNT)
               END-PERFORM
           END-IF
           .
       CASE-39-F64.
           MOVE A-VAL(1) TO S-FINITE-OVERHANG-PROJECTION
           MOVE A-VAL(2) TO S-FINITE-OVERHANG-GAP
           MOVE A-VAL(3) TO S-FINITE-OVERHANG-LEFT
           MOVE A-VAL(4) TO S-FINITE-OVERHANG-RIGHT
           CALL STATIC "rm_archgeom_overhang_fins_shade" USING
               BY REFERENCE S-FINITE-OVERHANG
               BY VALUE A-VAL(5)
               BY VALUE A-VAL(6)
               BY VALUE A-VAL(7)
               BY VALUE A-VAL(8)
               BY VALUE A-VAL(9)
               BY REFERENCE OUT-D
               BY REFERENCE DETAIL-REC
               RETURNING CODE-V
           IF CODE-V = 0
               ADD 1 TO GCOUNT
               MOVE OUT-D TO G-VAL(GCOUNT)
           END-IF
           .
       CASE-40-F64.
           MOVE A-VAL(1) TO S-FINITE-OVERHANG-PROJECTION
           MOVE A-VAL(2) TO S-FINITE-OVERHANG-GAP
           MOVE A-VAL(3) TO S-FINITE-OVERHANG-LEFT
           MOVE A-VAL(4) TO S-FINITE-OVERHANG-RIGHT
           MOVE A-VAL(6) TO S-WINDOW-GRID-WINDOW-WIDTH
           MOVE A-VAL(7) TO S-WINDOW-GRID-WINDOW-HEIGHT
           MOVE A-VAL(8) TO S-WINDOW-GRID-SPACING-X
           MOVE A-VAL(9) TO S-WINDOW-GRID-SPACING-Y
           MOVE A-VAL(10) TO S-WINDOW-GRID-COLUMNS
           MOVE A-VAL(11) TO S-WINDOW-GRID-ROWS
           MOVE 8191 TO SZ-1
           COMPUTE SZ-2 = A-VAL(10) * A-VAL(11)
           CALL STATIC "rm_archgeom_window_grid_shade" USING
               BY REFERENCE S-FINITE-OVERHANG
               BY VALUE A-VAL(5)
               BY REFERENCE S-WINDOW-GRID
               BY VALUE A-VAL(12)
               BY VALUE A-VAL(13)
               BY REFERENCE CELL-BUFFER-D
               BY VALUE SZ-1
               BY REFERENCE OUT-D
               BY REFERENCE DETAIL-REC
               RETURNING CODE-V
           IF CODE-V = 0
               PERFORM VARYING B FROM 1 BY 1 UNTIL B > SZ-2
                   ADD 1 TO GCOUNT
                   MOVE CELL-D(B) TO G-VAL(GCOUNT)
               END-PERFORM
               ADD 1 TO GCOUNT
               MOVE OUT-D TO G-VAL(GCOUNT)
           END-IF
           .
       SHOW-RESULT.
           IF CODE-V NOT = 0
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           DISPLAY FUNCTION TRIM(DOC-LABEL) ": " WITH NO ADVANCING
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > GCOUNT
               MOVE G-VAL(K) TO DOC-NUM
               DISPLAY FUNCTION TRIM(DOC-NUM) " " WITH NO ADVANCING
           END-PERFORM
           DISPLAY "".
