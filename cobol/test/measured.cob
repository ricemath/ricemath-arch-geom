      *> Checks of the -U calls: bits, correlation, diagnostics, notes and seams.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MEASURED-CHECKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rm-archgeom-constants.cpy".
       COPY "rm-archgeom-measured.cpy".
       01 PLAIN-OUT COMP-2.
       01 PLAIN-RAW REDEFINES PLAIN-OUT PIC X(8).
       01 NOMINAL COMP-2.
       01 NOMINAL-RAW REDEFINES NOMINAL PIC X(8).
       01 PLAIN-A COMP-2.
       01 PLAIN-B COMP-2.
       01 CODE-V PIC S9(9) COMP-5.
       01 KIND PIC S9(9) COMP-5.
       01 POSITION-V PIC S9(9) COMP-5.
       01 G1 COMP-2.
       01 G2 COMP-2.
       01 VAR COMP-2.
       01 DIFF COMP-2.
       01 HITS PIC 9(9) COMP-5.
       01 FAILS PIC 9(9) COMP-5 VALUE 0.
       01 WHAT PIC X(48).
       01 NAN-RAW PIC X(8).
       01 NAN-V REDEFINES NAN-RAW COMP-2.
       01 INF-RAW PIC X(8).
       01 INF-V REDEFINES INF-RAW COMP-2.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE X"000000000000F87F" TO NAN-RAW
           MOVE X"000000000000F07F" TO INF-RAW
      *> Plain call and measured call give the same nominal bits.
           MOVE 1.0 TO PLAIN-A
           MOVE 2.0 TO PLAIN-B
           CALL STATIC "rm_archgeom_pitch_angle" USING
               BY VALUE PLAIN-A BY VALUE PLAIN-B
               BY REFERENCE PLAIN-OUT BY REFERENCE U-DETAIL
               RETURNING CODE-V
           MOVE "plain call" TO WHAT
           PERFORM EXPECT-ZERO
           PERFORM SET-BASE
           PERFORM RUN-PITCH-ANGLE-U
           MOVE PITCH-ANGLE-U-CODE TO CODE-V
           MOVE "measured call" TO WHAT
           PERFORM EXPECT-ZERO
           MOVE PITCH-ANGLE-U-OUT-VALUE(1) TO NOMINAL
           IF NOMINAL-RAW NOT = PLAIN-RAW
               MOVE "nominal bits" TO WHAT
               PERFORM FAIL
           END-IF
           IF PITCH-ANGLE-U-OUT-NOTE(1) NOT = 0
               MOVE "no note" TO WHAT
               PERFORM FAIL
           END-IF
      *> Identity when the correlation is omitted.
           MOVE PITCH-ANGLE-U-GRAD(1) TO G1
           MOVE PITCH-ANGLE-U-GRAD(2) TO G2
           COMPUTE VAR = (G1 * 0.01) ** 2 + (G2 * 0.02) ** 2
           MOVE "identity variance" TO WHAT
           PERFORM CHECK-VARIANCE
      *> The full correlated sum.
           MOVE 1 TO PITCH-ANGLE-U-USE-CORR
           MOVE 1 TO PITCH-ANGLE-U-CORR(1)
           MOVE 0.5 TO PITCH-ANGLE-U-CORR(2)
           MOVE 0.5 TO PITCH-ANGLE-U-CORR(3)
           MOVE 1 TO PITCH-ANGLE-U-CORR(4)
           PERFORM RUN-PITCH-ANGLE-U
           MOVE PITCH-ANGLE-U-CODE TO CODE-V
           MOVE "correlated call" TO WHAT
           PERFORM EXPECT-ZERO
           COMPUTE VAR = VAR + 2 * 0.5 * G1 * G2 * 0.01 * 0.02
           MOVE "correlated variance" TO WHAT
           PERFORM CHECK-VARIANCE
      *> A correlation that is not symmetric is refused.
           MOVE 0.3 TO PITCH-ANGLE-U-CORR(3)
           PERFORM RUN-PITCH-ANGLE-U
           MOVE "bad correlation" TO WHAT
           MOVE PITCH-ANGLE-U-CODE TO CODE-V
           MOVE 7 TO KIND
           PERFORM EXPECT-KIND
      *> All inputs exact: zero standard deviation.
           PERFORM SET-BASE
           MOVE 0 TO PITCH-ANGLE-U-IN-STD-DEV(1)
           MOVE 0 TO PITCH-ANGLE-U-IN-STD-DEV(2)
           PERFORM RUN-PITCH-ANGLE-U
           MOVE PITCH-ANGLE-U-CODE TO CODE-V
           MOVE "exact call" TO WHAT
           PERFORM EXPECT-ZERO
           IF PITCH-ANGLE-U-OUT-STD-DEV(1) NOT = 0
               MOVE "exact inputs, zero deviation" TO WHAT
               PERFORM FAIL
           END-IF
      *> Diagnostics.
           PERFORM SET-BASE
           MOVE -0.1 TO PITCH-ANGLE-U-IN-STD-DEV(1)
           PERFORM RUN-PITCH-ANGLE-U
           MOVE PITCH-ANGLE-U-CODE TO CODE-V
           MOVE "negative std_dev" TO WHAT
           MOVE 6 TO KIND
           PERFORM EXPECT-KIND
           MOVE 0 TO HITS
           INSPECT U-DETAIL-REASON TALLYING HITS FOR ALL "std_dev"
           IF HITS = 0
               MOVE "std_dev named" TO WHAT
               PERFORM FAIL
           END-IF
           PERFORM SET-BASE
           MOVE INF-V TO PITCH-ANGLE-U-IN-STD-DEV(1)
           PERFORM RUN-PITCH-ANGLE-U
           MOVE PITCH-ANGLE-U-CODE TO CODE-V
           MOVE "infinite std_dev" TO WHAT
           MOVE 6 TO KIND
           PERFORM EXPECT-KIND
           PERFORM SET-BASE
           MOVE NAN-V TO PITCH-ANGLE-U-IN-STD-DEV(2)
           PERFORM RUN-PITCH-ANGLE-U
           MOVE PITCH-ANGLE-U-CODE TO CODE-V
           MOVE "NaN std_dev" TO WHAT
           MOVE 6 TO KIND
           PERFORM EXPECT-KIND
           PERFORM SET-BASE
           MOVE -1 TO PITCH-ANGLE-U-IN-VALUE(1)
           PERFORM RUN-PITCH-ANGLE-U
           MOVE PITCH-ANGLE-U-CODE TO CODE-V
           MOVE "invalid nominal" TO WHAT
           MOVE RM-ARCHGEOM-INVALID-INPUT TO KIND
           PERFORM EXPECT-KIND
           IF U-DETAIL-REASON = SPACES
               MOVE "plain failure reason kept" TO WHAT
               PERFORM FAIL
           END-IF
      *> A limit crossing keeps the full result and names the input.
           MOVE 0.1 TO SLOPE-FACTOR-U-IN-VALUE(1)
           MOVE 0.1 TO SLOPE-FACTOR-U-IN-STD-DEV(1)
           PERFORM RUN-SLOPE-FACTOR-U
           MOVE SLOPE-FACTOR-U-CODE TO CODE-V
           MOVE "limit crossing succeeds" TO WHAT
           PERFORM EXPECT-ZERO
           MOVE SLOPE-FACTOR-U-OUT-NOTE(1) TO U-NOTE-CODE
           COMPUTE KIND = FUNCTION MOD(U-NOTE-CODE, 256)
           COMPUTE POSITION-V = U-NOTE-CODE / 256
           IF KIND NOT = 1 OR POSITION-V NOT = 1
               MOVE "near_limit kind and input" TO WHAT
               PERFORM FAIL
           END-IF
           PERFORM NOTE-TEXT-U
           MOVE 0 TO HITS
           INSPECT U-NOTE-TEXT TALLYING HITS FOR ALL "near_limit"
           IF HITS = 0
               MOVE "note text" TO WHAT
               PERFORM FAIL
           END-IF
      *> A jump seam leaves no usable output: the call fails.
           PERFORM SET-STAIR
           MOVE 1.25 TO STAIR-LAYOUT-U-IN-VALUE(1)
           PERFORM RUN-STAIR-LAYOUT-U
           MOVE STAIR-LAYOUT-U-CODE TO CODE-V
           MOVE "seam with no usable output fails" TO WHAT
           MOVE 8 TO KIND
           PERFORM EXPECT-KIND
      *> Away from the seam the same call has no note.
           PERFORM SET-STAIR
           PERFORM RUN-STAIR-LAYOUT-U
           MOVE STAIR-LAYOUT-U-CODE TO CODE-V
           MOVE "no seam call" TO WHAT
           PERFORM EXPECT-ZERO
           IF STAIR-LAYOUT-U-OUT-NOTE(1) NOT = 0
               OR STAIR-LAYOUT-U-OUT-NOTE(2) NOT = 0
               OR STAIR-LAYOUT-U-OUT-NOTE(4) NOT = 0
               MOVE "no seam, no note" TO WHAT
               PERFORM FAIL
           END-IF
           IF FAILS NOT = 0
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           DISPLAY "measured checks ok"
           STOP RUN.
       SET-BASE.
           MOVE 0 TO PITCH-ANGLE-U-USE-CORR
           MOVE 1.0 TO PITCH-ANGLE-U-IN-VALUE(1)
           MOVE 0.01 TO PITCH-ANGLE-U-IN-STD-DEV(1)
           MOVE 2.0 TO PITCH-ANGLE-U-IN-VALUE(2)
           MOVE 0.02 TO PITCH-ANGLE-U-IN-STD-DEV(2)
           .
       SET-STAIR.
           MOVE 0 TO STAIR-LAYOUT-U-USE-CORR
           MOVE 1.2 TO STAIR-LAYOUT-U-IN-VALUE(1)
           MOVE 0.002 TO STAIR-LAYOUT-U-IN-STD-DEV(1)
           MOVE 0.25 TO STAIR-LAYOUT-U-IN-VALUE(2)
           MOVE 0 TO STAIR-LAYOUT-U-IN-STD-DEV(2)
           MOVE 0.28 TO STAIR-LAYOUT-U-IN-VALUE(3)
           MOVE 0 TO STAIR-LAYOUT-U-IN-STD-DEV(3)
           .
       CHECK-VARIANCE.
           COMPUTE DIFF = FUNCTION ABS(PITCH-ANGLE-U-OUT-STD-DEV(1) ** 2
               - VAR)
           IF DIFF > 0.000000000001 * VAR
               PERFORM FAIL
           END-IF
           .
       EXPECT-ZERO.
           IF CODE-V NOT = 0
               PERFORM FAIL
           END-IF
           .
       EXPECT-KIND.
           IF FUNCTION MOD(CODE-V, 256) NOT = KIND
               PERFORM FAIL
           END-IF
           .
       FAIL.
           DISPLAY "failed: " WHAT
           ADD 1 TO FAILS
           .
       COPY "rm-archgeom-measured-calls.cpy".
