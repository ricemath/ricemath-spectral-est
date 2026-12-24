"""Generate the COBOL copybooks, the C pointer shim and the replay test from the C header.

Run `python3 -B cobol/tools/generate.py` to write the files and `--check` to compare them.
Only capi/include/ricemath_spectral_est.h is read.
"""

import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = (ROOT / 'capi/include/ricemath_spectral_est.h').read_text()

SCALARS = {'double': (8, 'COMP-2'), 'float': (4, 'COMP-1'),
           'size_t': (8, 'BINARY-DOUBLE UNSIGNED'), 'uint32_t': (4, 'BINARY-LONG UNSIGNED'),
           'int32_t': (4, 'BINARY-LONG')}


def up(name):
    return name.upper().replace('_', '-')


def parse():
    structs = {}
    order = []
    for body, name in re.findall(r'typedef struct \{(.*?)\} (\w+);', HEADER, re.S):
        members = []
        for decl in body.split(';'):
            decl = decl.strip()
            if not decl:
                continue
            m = re.match(r'(?:const )?(\w+)\s*(\*?)\s*(.*)$', decl, re.S)
            typ, star, names = m.groups()
            for part in names.split(','):
                part = part.strip().lstrip('*').strip()
                arr = re.match(r'(\w+)\[(\d+)\]', part)
                if arr:
                    members.append((typ + '[]', arr.group(1), int(arr.group(2))))
                elif star or decl.split()[1:2] == ['*']:
                    members.append(('ptr', part, 0))
                else:
                    members.append((typ, part, 0))
        # A pointer is written "const double *data" or "double *staging".
        fixed = []
        for typ, name_, cnt in members:
            fixed.append((typ, name_, cnt))
        structs[name] = fixed
        order.append(name)
    for s in order:
        structs[s] = [(t, n, c) for t, n, c in structs[s]]
    exports = re.findall(r'int32_t (rm_spectralest_\w+)\((rm_\w+) a, rm_detail \*detail\);', HEADER)
    enum = re.search(r'enum \{(.*?)\};', HEADER, re.S).group(1)
    codes = re.findall(r'(RM_\w+)=(\d+)', enum)
    return structs, order, exports, codes


STRUCTS, ORDER, EXPORTS, CODES = parse()


def layout(tname):
    """Return (size, align) of a struct from the C rules."""
    pos, top = 0, 1
    for typ, _, cnt in STRUCTS[tname]:
        size, align = member_size(typ, cnt)
        pos += (-pos) % align + size
        top = max(top, align)
    return pos + (-pos) % top, top


def member_size(typ, cnt):
    if typ == 'ptr':
        return 8, 8
    if typ == 'uint8_t[]':
        return cnt, 1
    if typ in SCALARS:
        return SCALARS[typ][0], SCALARS[typ][0]
    return layout(typ)


def emit(tname, prefix, level, out, step=4):
    """Write the member lines of one struct. Padding is explicit, so no SYNC is needed."""
    ind = ' ' * step * (1 if level > 1 else 0)
    pos = 0
    child = 5 if level == 1 else level + 5
    ind = ' ' * (2 * (child // 5))
    for typ, name, cnt in STRUCTS[tname]:
        size, align = member_size(typ, cnt)
        pad = (-pos) % align
        if pad:
            out.append(f'{ind}{child:02} FILLER PIC X({pad}).')
        pos += pad + size
        item = f'{prefix}-{up(name)}'
        if typ == 'ptr':
            out.append(f'{ind}{child:02} {item} USAGE POINTER.')
        elif typ == 'uint8_t[]':
            out.append(f'{ind}{child:02} {item} PIC X({cnt}).')
        elif typ in SCALARS:
            out.append(f'{ind}{child:02} {item} USAGE {SCALARS[typ][1]}.')
        else:
            out.append(f'{ind}{child:02} {item}.')
            emit(typ, item, child, out)
    total = layout(tname)[0]
    if level == 1 and total != pos:
        out.append(f'{ind}{child:02} FILLER PIC X({total - pos}).')


def group(tname):
    prefix = up(tname)
    out = [f'01 {prefix}.']
    emit(tname, prefix, 1, out)
    return out


def element(typ):
    """Return (flat kind, members per element) of a view or buffer type."""
    m = re.match(r'rm_(?:view|buffer)_(.+)$', typ)
    e = m.group(1)
    if e in ('f64', 'f32', 'usize'):
        return e, 1
    base, _, prec = e.rpartition('_')
    return prec, {'complex': 2, 'complexvariance': 3, 'polar': 4, 'toneresult': 2}[base]


def is_array(typ):
    return typ.startswith(('rm_view_', 'rm_buffer_'))


def sizes(op, name):
    base = op.removesuffix('_f32')
    n = {'x': 16, 'y': 16, 't': 16, 'std_dev': 1, 'frequencies': 3, 'window': 8, 'scratch': 8192,
         'work': 8192, 'power': 9, 'uncertainty_std_dev': 9, 'bias': 9, 'degrees_of_freedom': 9,
         'result': 1, 'used': 1, 'archive': 16, 'ratios': 2, 'f': 9, 'variance': 16, 'out': 16}[name]
    if name in ('power', 'uncertainty_std_dev', 'bias', 'degrees_of_freedom'):
        n = 3 if base.startswith('lomb') else 5 if base.startswith('welch') else 9
    if name == 'out':
        n = (32 if base == 'dpss' else 8 if base in ('cosine_window', 'kaiser')
             else 25 if base.startswith('stft') else 1 if base == 'naff' else 16)
    if name == 'variance' and base.startswith('stft'):
        n = 25
    if name == 'x' and base == 'istft':
        n = 5
    if name == 'out' and base == 'istft':
        n = 8
    return n


def view_len(op, name):
    base = op.removesuffix('_f32')
    if name == 'x' and base in ('welch_new', 'welch_finish'):
        return 0
    return sizes(op, name)


SCALAR_VALUES = {'window': 1, 'symmetry': 1, 'beta': 2, 'half_bandwidth': 2.5, 'rate': 2,
                 'overlap': 4, 'detrend': 1, 'scaling': 0, 'hop': 2, 'taper_count': 3,
                 'weighting': 1, 'terms': 1, 'fit_mean': 1, 'power': 0.5, 'samples': 16}


def scalar_value(op, name):
    base = op.removesuffix('_f32')
    if name == 'count':
        return 2 if base == 'dpss' else 3 if base == 'fast_scratch_len' else 1
    return SCALAR_VALUES[name]


def fmt(v):
    return str(v)


def array_names(name, kind):
    return f'A-{up(name)}-{kind.upper()}', f'S-{up(name)}-{kind.upper()}'


def plan():
    """Collect the shared arrays: (name, kind) -> flat element count."""
    arrays = {}
    for export, req in EXPORTS:
        op = export.removeprefix('rm_spectralest_')
        for typ, name, _ in STRUCTS[req]:
            if is_array(typ):
                kind, k = element(typ)
                n = max(sizes(op, name), 1) * k
                arrays[(name, kind)] = max(arrays.get((name, kind), 0), n)
    return arrays


def fill_lines(op, name, typ, arr, n):
    base = op.removesuffix('_f32')
    kind, k = element(typ)
    out = []
    if k == 2:
        if name == 'std_dev':
            out += [f'    PERFORM VARYING I FROM 1 BY 1 UNTIL I > {n}',
                    f'        MOVE 0.01 TO {arr}-E(2 * I - 1)', f'        MOVE 0.02 TO {arr}-E(2 * I)',
                    '    END-PERFORM']
        elif base == 'istft':
            out += [f'    MOVE 8 TO {arr}-E(1)']
        else:
            angle = '2 * 3.141592653589793 * 0.2 * (I - 1)'
            out += [f'    PERFORM VARYING I FROM 1 BY 1 UNTIL I > {n}',
                    f'        COMPUTE {arr}-E(2 * I - 1) = FUNCTION COS({angle})',
                    f'        COMPUTE {arr}-E(2 * I) = FUNCTION SIN({angle})', '    END-PERFORM']
        return out
    expr = {'window': '1', 'std_dev': '0.1', 'frequencies': '0.1 + 0.1 * (I - 1)',
            't': '(I - 1) + 0.01 * FUNCTION SIN(I - 1)'}.get(
                name, 'FUNCTION SIN(0.7 * (I - 1)) + 0.1 * (I - 1)')
    return [f'    PERFORM VARYING I FROM 1 BY 1 UNTIL I > {n}',
            f'        COMPUTE {arr}-E(I) = {expr}', '    END-PERFORM']


def case(op, req):
    base = op.removesuffix('_f32')
    st = up(req)
    f32 = op.endswith('_f32')
    out = [f'CASE-{up(op)}.', f'    MOVE "{op}" TO OP-NAME',
           f'    MOVE {"0.001" if f32 else "0.00000001"} TO TOL',
           f'    INITIALIZE {st}', '    INITIALIZE RM-DETAIL']
    outputs = []
    for typ, name, _ in STRUCTS[req]:
        p = f'{st}-{up(name)}'
        if is_array(typ):
            kind, k = element(typ)
            arr, stg = array_names(name, kind)
            n = sizes(op, name)
            out += [f'    INITIALIZE {arr}', f'    SET {p}-DATA TO ADDRESS OF {arr}',
                    f'    MOVE {view_len(op, name)} TO {p}-LEN']
            if typ.startswith('rm_buffer_'):
                out += [f'    INITIALIZE {stg}', f'    SET {p}-STAGING TO ADDRESS OF {stg}']
                if name not in ('scratch', 'work', 'archive'):
                    outputs.append((name, n * k, kind, arr))
            elif n > 0:
                out += fill_lines(op, name, typ, arr, n)
        elif typ in SCALARS:
            out.append(f'    MOVE {fmt(scalar_value(op, name))} TO {p}')
        else:
            vals = [3, 4] if name == 'value' else [0.25, 0.25, 0]
            for (_, member, _), v in zip(STRUCTS[typ], vals):
                out.append(f'    MOVE {v} TO {p}-{up(member)}')
    shim = f'rmc_{op}'
    if base == 'welch_finish':
        push = 'rmc_welch_push' + ('_f32' if f32 else '')
        arr = array_names('x', 'f32' if f32 else 'f64')[0]
        out += ['    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 16',
                f'        COMPUTE {arr}-E(I) = FUNCTION SIN(0.7 * (I - 1)) + 0.1 * (I - 1)',
                '    END-PERFORM', f'    MOVE 16 TO {st}-X-LEN',
                f'    CALL "{push}" USING {st} RM-DETAIL RETURNING RM-STATUS',
                '    PERFORM CHECK-STATUS', f'    MOVE 0 TO {st}-X-LEN']
    out += [f'    CALL "{shim}" USING {st} RM-DETAIL RETURNING RM-STATUS',
            '    PERFORM CHECK-STATUS']
    for name, cnt, kind, arr in outputs:
        out += [f'    MOVE "{name}" TO OUT-NAME', f'    MOVE {cnt} TO OUT-COUNT',
                f'    SET ADDRESS OF CMP-{kind.upper()} TO ADDRESS OF {arr}',
                f'    PERFORM COMPARE-{kind.upper()}']
    out.append(f'    ADD 1 TO CASES-DONE.')
    return out


def replay():
    arrays = plan()
    ops = [(e.removeprefix('rm_spectralest_'), r) for e, r in EXPORTS]
    plain = [(o, r) for o, r in ops if not o.endswith('_f32')]
    lookup = dict(ops)
    ws = []
    for (name, kind), n in sorted(arrays.items()):
        pic = {'f64': 'COMP-2', 'f32': 'COMP-1', 'usize': 'BINARY-DOUBLE UNSIGNED'}[kind]
        a, s = array_names(name, kind)
        ws += [f'01 {a}.', f'    05 {a}-E USAGE {pic} OCCURS {n}.',
               f'01 {s}.', f'    05 {s}-E USAGE {pic} OCCURS {n}.']
    main = []
    for o, _ in plain:
        main += [f'    PERFORM CASE-{up(o)}', f'    PERFORM CASE-{up(o)}-F32']
    layout_checks = []
    for o, r in ops:
        layout_checks.append(f'    IF FUNCTION LENGTH({up(r)}) NOT = {layout(r)[0]}')
        layout_checks.append(f'        DISPLAY "FAIL: layout of {r}" UPON SYSERR')
        layout_checks.append('        STOP RUN RETURNING 1')
        layout_checks.append('    END-IF')
    body = []
    for o, r in ops:
        body += case(o, r) + ['']
    errors = []
    if 'cosine_window' in lookup:
        c = up(lookup['cosine_window'])
        errors += [f'    MOVE 99 TO {c}-WINDOW',
                   f'    CALL "rmc_cosine_window" USING {c} RM-DETAIL RETURNING RM-STATUS',
                   '    MOVE "window" TO WANT-ARG', '    PERFORM EXPECT-REJECTED',
                   f'    MOVE 1 TO {c}-WINDOW', f'    MOVE 0 TO {c}-OUT-LEN',
                   f'    CALL "rmc_cosine_window" USING {c} RM-DETAIL RETURNING RM-STATUS',
                   '    MOVE "out" TO WANT-ARG', '    PERFORM EXPECT-REJECTED']
        w = up(lookup['welch'])
        errors += [f'    MOVE -1 TO {w}-RATE',
                   f'    CALL "rmc_welch" USING {w} RM-DETAIL RETURNING RM-STATUS',
                   '    MOVE "rate" TO WANT-ARG', '    PERFORM EXPECT-REJECTED']
    text = f'''*> Generated by cobol/tools/generate.py. Do not edit.
*> Given every C export, when its COBOL call runs, then the outputs match the C oracle.
IDENTIFICATION DIVISION.
PROGRAM-ID. REPLAY.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT ORACLE-FILE ASSIGN TO DYNAMIC ORACLE-PATH
        ORGANIZATION IS LINE SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD ORACLE-FILE.
01 ORACLE-REC PIC X(8192).
WORKING-STORAGE SECTION.
COPY RMSTATUS.
COPY RMTYPES.
COPY RMARGS.
01 ORACLE-PATH PIC X(256) VALUE "target/r-oracle.tsv".
01 ENV-PATH PIC X(256).
01 RM-STATUS BINARY-LONG.
01 OP-NAME PIC X(40).
01 OUT-NAME PIC X(40).
01 WANT-ARG PIC X(40).
01 TSV-OP PIC X(40).
01 TSV-NAME PIC X(40).
01 TSV-REST PIC X(8000).
01 TOK PIC X(64).
01 PTR BINARY-LONG.
01 I BINARY-LONG.
01 OUT-COUNT BINARY-LONG.
01 EXP-COUNT BINARY-LONG.
01 CASES-DONE BINARY-LONG VALUE 0.
01 TOL USAGE COMP-2.
01 DIFF USAGE COMP-2.
01 LIM USAGE COMP-2.
01 EXP-TABLE.
    05 EXP-VALUE USAGE COMP-2 OCCURS 400.
01 CMP-F64 BASED.
    05 CMP-F64-E USAGE COMP-2 OCCURS 400.
01 CMP-F32 BASED.
    05 CMP-F32-E USAGE COMP-1 OCCURS 400.
01 CMP-USIZE BASED.
    05 CMP-USIZE-E USAGE BINARY-DOUBLE UNSIGNED OCCURS 400.
{chr(10).join(ws)}
PROCEDURE DIVISION.
MAIN.
    ACCEPT ENV-PATH FROM ENVIRONMENT "RICEMATH_COBOL_ORACLE"
    IF ENV-PATH NOT = SPACES
        MOVE ENV-PATH TO ORACLE-PATH
    END-IF
    OPEN INPUT ORACLE-FILE
{chr(10).join(layout_checks)}
{chr(10).join(main)}
{chr(10).join(errors)}
    READ ORACLE-FILE
        AT END CONTINUE
        NOT AT END
            DISPLAY "FAIL: the oracle has more lines" UPON SYSERR
            STOP RUN RETURNING 9
    END-READ
    CLOSE ORACLE-FILE
    DISPLAY "COBOL replay PASS: all {len(ops)} C exports, both precisions, "
        "and three rejected inputs"
    STOP RUN RETURNING 0.

CHECK-STATUS.
    IF RM-STATUS NOT = 0
        DISPLAY "FAIL: " FUNCTION TRIM(OP-NAME) " status " RM-STATUS " "
            FUNCTION TRIM(RM-DETAIL-ARGUMENT) " " FUNCTION TRIM(RM-DETAIL-REASON)
            UPON SYSERR
        STOP RUN RETURNING 1
    END-IF.

EXPECT-REJECTED.
    IF RM-STATUS = 0
        DISPLAY "FAIL: input accepted, wanted a rejection of "
            FUNCTION TRIM(WANT-ARG) UPON SYSERR
        STOP RUN RETURNING 2
    END-IF
    IF RM-DETAIL-ARGUMENT(1:FUNCTION LENGTH(FUNCTION TRIM(WANT-ARG)))
        NOT = FUNCTION TRIM(WANT-ARG)
        DISPLAY "FAIL: wanted argument " FUNCTION TRIM(WANT-ARG) ", got "
            FUNCTION TRIM(RM-DETAIL-ARGUMENT) UPON SYSERR
        STOP RUN RETURNING 2
    END-IF.

READ-EXPECTED.
    READ ORACLE-FILE
        AT END
            DISPLAY "FAIL: the oracle ended before " FUNCTION TRIM(OP-NAME) UPON SYSERR
            STOP RUN RETURNING 3
    END-READ
    MOVE SPACES TO TSV-OP TSV-NAME TSV-REST
    UNSTRING ORACLE-REC DELIMITED BY X"09" INTO TSV-OP TSV-NAME TSV-REST
    IF TSV-OP NOT = OP-NAME OR TSV-NAME NOT = OUT-NAME
        DISPLAY "FAIL: oracle line " FUNCTION TRIM(TSV-OP) " " FUNCTION TRIM(TSV-NAME)
            ", wanted " FUNCTION TRIM(OP-NAME) " " FUNCTION TRIM(OUT-NAME) UPON SYSERR
        STOP RUN RETURNING 3
    END-IF
    MOVE 1 TO PTR
    MOVE 0 TO EXP-COUNT
    PERFORM UNTIL EXP-COUNT >= OUT-COUNT
        MOVE SPACES TO TOK
        UNSTRING TSV-REST DELIMITED BY "," INTO TOK WITH POINTER PTR
        ADD 1 TO EXP-COUNT
        INSPECT TOK CONVERTING "e" TO "E"
        COMPUTE EXP-VALUE(EXP-COUNT) = FUNCTION NUMVAL-F(TOK)
    END-PERFORM.

REPORT-MISMATCH.
    DISPLAY "FAIL: " FUNCTION TRIM(OP-NAME) " " FUNCTION TRIM(OUT-NAME) " value " I
        " differs from the C result" UPON SYSERR
    STOP RUN RETURNING 4.

COMPARE-F64.
    PERFORM READ-EXPECTED
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > OUT-COUNT
        COMPUTE DIFF = FUNCTION ABS(CMP-F64-E(I) - EXP-VALUE(I))
        COMPUTE LIM = TOL * (1 + FUNCTION ABS(EXP-VALUE(I)))
        IF DIFF > LIM
            PERFORM REPORT-MISMATCH
        END-IF
    END-PERFORM.

COMPARE-F32.
    PERFORM READ-EXPECTED
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > OUT-COUNT
        COMPUTE DIFF = FUNCTION ABS(CMP-F32-E(I) - EXP-VALUE(I))
        COMPUTE LIM = TOL * (1 + FUNCTION ABS(EXP-VALUE(I)))
        IF DIFF > LIM
            PERFORM REPORT-MISMATCH
        END-IF
    END-PERFORM.

COMPARE-USIZE.
    PERFORM READ-EXPECTED
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > OUT-COUNT
        IF CMP-USIZE-E(I) NOT = EXP-VALUE(I)
            PERFORM REPORT-MISMATCH
        END-IF
    END-PERFORM.

{chr(10).join(body)}
'''
    # Paragraph names for the f32 cases carry the suffix from the op name.
    return text.replace('-F32-F32', '-F32')


def cases_fix(text):
    return text


def copybooks():
    status = ['*> Generated by cobol/tools/generate.py from the C header. Do not edit.',
              '*> Status codes returned by every call.']
    for name, value in CODES:
        status.append(f'78 {name.replace("_", "-")} VALUE {value}.')
    types = ['*> Generated by cobol/tools/generate.py from the C header. Do not edit.',
             '*> C structs with explicit padding: double is COMP-2, float is COMP-1,',
             '*> size_t is BINARY-DOUBLE UNSIGNED, a C pointer is POINTER.']
    args = ['*> Generated by cobol/tools/generate.py from the C header. Do not edit.',
            '*> One argument record for each C function. Pass it BY REFERENCE to the rmc_ shim.']
    request_types = {r for _, r in EXPORTS}
    for t in ORDER:
        (args if t in request_types else types).extend(group(t))
    return {'copy/RMSTATUS.cpy': status, 'copy/RMTYPES.cpy': types, 'copy/RMARGS.cpy': args}


def shim():
    out = ['/* Generated by cobol/tools/generate.py from the C header. Do not edit.',
           '   The C functions take their argument record BY VALUE. A COBOL CALL cannot pass a',
           '   record that way, so each rmc_ function takes a pointer and makes the C call. */',
           '#include "ricemath_spectral_est.h"', '']
    for export, req in EXPORTS:
        op = export.removeprefix('rm_spectralest_')
        out += [f'int32_t rmc_{op}(const {req} *a, rm_detail *detail);',
                f'int32_t rmc_{op}(const {req} *a, rm_detail *detail)',
                f'{{ return {export}(*a, detail); }}', '']
    return out


def outputs():
    files = {'c/rm_cobol.c': shim(), 'test/replay.cob': replay().split('\n')}
    files.update(copybooks())
    return files


def main():
    check = '--check' in sys.argv
    bad = False
    for rel, lines in outputs().items():
        path = ROOT / 'cobol' / rel
        text = '\n'.join(lines).rstrip('\n') + '\n'
        if check:
            if not path.exists() or path.read_text() != text:
                print(f'out of date: cobol/{rel}')
                bad = True
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main())
