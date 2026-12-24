      *> One plain call that works and one that fails; shows the error kind and the detail text.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RAFTER-EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rm-archgeom-error-detail.cpy" REPLACING ==:P:== BY ==ERR-DETAIL==.
       01 RUN-V COMP-2.
       01 PITCH-V COMP-2.
       01 OUT-V COMP-2.
       01 CODE-V PIC S9(9) COMP-5.
       01 SHOW PIC -9.999999.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE 4.0 TO RUN-V
           MOVE 0.75 TO PITCH-V
           CALL STATIC "rm_archgeom_rafter_length" USING
               BY VALUE RUN-V BY VALUE PITCH-V
               BY REFERENCE OUT-V BY REFERENCE ERR-DETAIL
               RETURNING CODE-V
           IF CODE-V = 0
               MOVE OUT-V TO SHOW
               DISPLAY "rafter length " SHOW
           END-IF
           MOVE -4.0 TO RUN-V
           CALL STATIC "rm_archgeom_rafter_length" USING
               BY VALUE RUN-V BY VALUE PITCH-V
               BY REFERENCE OUT-V BY REFERENCE ERR-DETAIL
               RETURNING CODE-V
           IF CODE-V NOT = 0
               INSPECT ERR-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
               INSPECT ERR-DETAIL-REASON REPLACING ALL LOW-VALUE BY SPACE
               DISPLAY "code " CODE-V
               DISPLAY "field " FUNCTION TRIM(ERR-DETAIL-FIELD)
               DISPLAY "reason " FUNCTION TRIM(ERR-DETAIL-REASON)
           END-IF
           STOP RUN.
