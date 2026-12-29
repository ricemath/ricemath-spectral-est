/* Own declarations of the Excel C API facts that this add-in uses.
 * The source is the public C API reference (interface facts only). No SDK file is used.
 * 64-bit Windows only: the layout below is the 64-bit layout. */
#ifndef XLL_ABI_H
#define XLL_ABI_H
#include <stddef.h>
#include <stdint.h>

#if !defined(_WIN64)
#error "excel-xll builds for 64-bit Windows only"
#endif

typedef wchar_t XCHAR;

typedef struct xloper12 XLOPER12;

/* Layout on 64-bit Windows: the value part is a union of 24 bytes (its widest member is a
 * pointer and two 32-bit numbers, padded to the size of the reference member), then the
 * 32-bit type word at offset 24, then 4 bytes of tail padding: 32 bytes in all. */
struct xloper12 {
    union {
        double num;
        XCHAR *str;
        int32_t xbool;
        int32_t err;
        int32_t w;
        struct {
            XLOPER12 *lparray;
            int32_t rows;
            int32_t columns;
        } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};

_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 is 32 bytes on 64-bit Windows");
_Static_assert(__builtin_offsetof(XLOPER12, xltype) == 24, "xltype is at offset 24");
_Static_assert(sizeof(((XLOPER12 *)0)->val) == 24, "the value union is 24 bytes");

/* Type codes. */
enum {
    xltypeNum = 0x0001,
    xltypeStr = 0x0002,
    xltypeBool = 0x0004,
    xltypeRef = 0x0008,
    xltypeErr = 0x0010,
    xltypeFlow = 0x0020,
    xltypeMulti = 0x0040,
    xltypeMissing = 0x0080,
    xltypeNil = 0x0100,
    xltypeSRef = 0x0400,
    xltypeInt = 0x0800
};

/* Error codes. */
enum {
    xlerrNull = 0,
    xlerrDiv0 = 7,
    xlerrValue = 15,
    xlerrRef = 23,
    xlerrName = 29,
    xlerrNum = 36,
    xlerrNA = 42
};

/* Return codes of Excel12v. */
enum { xlretSuccess = 0 };

/* Function numbers. xlSpecial marks the numbers that are not worksheet functions. */
enum {
    xlSpecial = 0x4000,
    xlfRegister = 149,
    xlCoerce = 2 + xlSpecial,
    xlGetName = 9 + xlSpecial,
    xlFree = 0 + xlSpecial
};

/* Entry point that the Excel process exports. */
typedef int (*xll_callback12)(int function, int count, XLOPER12 **arguments, XLOPER12 *result);

#define XLL_EXPORT __declspec(dllexport)

#endif
