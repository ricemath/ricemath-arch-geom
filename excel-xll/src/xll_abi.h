/* Own declarations for the Excel C interface: 64-bit Windows only. No SDK header. */
#ifndef ARCHGEOM_XLL_ABI_H
#define ARCHGEOM_XLL_ABI_H
#include <windows.h> // IWYU pragma: export
#include <stddef.h> // IWYU pragma: export
#include <stdint.h>
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The reference arm occupies 20 bytes (count plus four 32-bit coordinates).
 * Eight-byte union alignment rounds that to 24; the type is at 24, total 32. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "64-bit Windows ABI");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xlretSuccess = 0, xlerrValue = 15, xlerrNA = 42, xlerrNum = 36, xlSpecial = 0x4000,
       xlFree = xlSpecial, xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9,
       xlfRegister = 149 };
#define TYPES_ONE "QB$"
#define TYPES_TWO "QBB$"
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
#endif
