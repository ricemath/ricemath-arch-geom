      *> Plain call first, then the -U call of the same function, with its note text.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MEASURED-EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rm-archgeom-measured.cpy".
       01 RISE-V COMP-2.
       01 RUN-V COMP-2.
       01 ANGLE-V COMP-2.
       01 CODE-V PIC S9(9) COMP-5.
       01 SHOW PIC -9.999999.
       01 HITS PIC 9(9) COMP-5.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE 1.0 TO RISE-V
           MOVE 2.0 TO RUN-V
           CALL STATIC "rm_archgeom_pitch_angle" USING
               BY VALUE RISE-V BY VALUE RUN-V
               BY REFERENCE ANGLE-V BY REFERENCE U-DETAIL
               RETURNING CODE-V
           MOVE ANGLE-V TO SHOW
           DISPLAY "plain angle " SHOW
           MOVE 1.0 TO PITCH-ANGLE-U-IN-VALUE(1)
           MOVE 0.01 TO PITCH-ANGLE-U-IN-STD-DEV(1)
           MOVE 2.0 TO PITCH-ANGLE-U-IN-VALUE(2)
           MOVE 0.02 TO PITCH-ANGLE-U-IN-STD-DEV(2)
           PERFORM RUN-PITCH-ANGLE-U
           MOVE PITCH-ANGLE-U-OUT-VALUE(1) TO SHOW
           DISPLAY "measured angle " SHOW
           MOVE PITCH-ANGLE-U-OUT-STD-DEV(1) TO SHOW
           DISPLAY "std_dev " SHOW
           MOVE 0.1 TO SLOPE-FACTOR-U-IN-VALUE(1)
           MOVE 0.1 TO SLOPE-FACTOR-U-IN-STD-DEV(1)
           PERFORM RUN-SLOPE-FACTOR-U
           MOVE SLOPE-FACTOR-U-OUT-NOTE(1) TO U-NOTE-CODE
           PERFORM NOTE-TEXT-U
           INSPECT U-NOTE-TEXT TALLYING HITS FOR ALL "near_limit"
           IF HITS = 0
               DISPLAY "note text lacks near_limit"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           DISPLAY "note: " FUNCTION TRIM(U-NOTE-TEXT)
           STOP RUN.
       COPY "rm-archgeom-measured-calls.cpy".
