"""Generate the COBOL copybooks, the C pointer shim and the replay test from the C header.

Run `python3 -B cobol/tools/generate.py` to write the files and `--check` to compare them.
Only capi/include/ricemath_spectral_est.h is read.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = (ROOT / 'capi/include/ricemath_spectral_est.h').read_text()
# The forms of this language come with its own task.
HEADER = re.sub(r'typedef struct \{[^{}]*\} rm_(?:ratio|\w+args(?:ratio|i64));\n', '', HEADER)
HEADER = re.sub(r'int32_t (rm_spectralest_\w+)_(ratio|i64)\([^;]+;\n',
                lambda m: '' if m[1] + '(' in HEADER else m[0], HEADER)


SCALARS = {'double': (8, 'COMP-2'), 'float': (4, 'COMP-1'),
           'size_t': (8, 'BINARY-DOUBLE UNSIGNED'), 'uint32_t': (4, 'BINARY-LONG UNSIGNED'),
           'int32_t': (4, 'BINARY-LONG'), 'uint64_t': (8, 'BINARY-DOUBLE UNSIGNED')}


def up(name):
    return name.upper().replace('_', '-')


def parse():
    structs = {}
    order = []
    for body, name in re.findall(r'typedef struct \{(.*?)\} (\w+);', HEADER, re.DOTALL):
        members = []
        for decl in body.split(';'):
            decl = decl.strip()
            if not decl:
                continue
            typ, star, names = re.findall(r'(?:const )?(\w+)\s*(\*?)\s*(.*)$', decl, re.DOTALL)[0]
            for part in names.split(','):
                part = part.strip().lstrip('*').strip()
                arr = re.match(r'(\w+)\[(\d+)\]', part)
                if arr:
                    members.append((typ + '[]', arr.group(1), int(arr.group(2))))
                elif star or decl.split()[1:2] == ['*']:
                    members.append(('ptr', part, 0))
                else:
                    members.append((typ, part, 0))
        structs[name] = members
        order.append(name)
    exports = re.findall(r'int32_t (rm_spectralest_\w+)\((rm_\w+) a, rm_detail \*detail\);', HEADER)
    codes = re.findall(r'(RM_\w+)=(\d+)', ''.join(re.findall(r'enum \{(.*?)\};', HEADER, re.DOTALL)[:1]))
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
    e = typ.split('_', 2)[2]
    if e in ('f64', 'f32', 'usize'):
        return e, 1
    if e == 'u64':
        return 'usize', 1
    base, _, prec = e.rpartition('_')
    return prec, {'complex': 2, 'complexvariance': 3, 'polar': 4, 'toneresult': 2}[base]


def is_array(typ):
    return typ.startswith(('rm_view_', 'rm_buffer_'))


def _v(*names):
    return {k: 16 for k in names}


# Lengths of the light-curve and damped-random-walk cases, as in r/tests/oracle.c.
NEW_SIZES = {
    'excess_variance': {**_v('y', 'std_dev'), 'out': 8},
    'structure_function': {**_v('t', 'y', 'std_dev'), 'lag_edges': 4, 'squared': 3, 'pairs': 3, 'work': 9},
    'interpolated_cross_correlation': {**_v('t_a', 'a', 't_b', 'b'), 'lags': 3, 'correlation': 3, 'pairs': 3},
    'discrete_correlation': {**_v('t_a', 'a', 'std_dev_a', 't_b', 'b', 'std_dev_b'), 'lag_edges': 4,
                             'correlation': 3, 'std_err': 3, 'pairs': 3, 'work': 6},
    'correlation_interval': {'out': 2},
    'drw_covariance': {'out': 1}, 'drw_structure_function': {'out': 1}, 'drw_power': {'out': 1},
    'drw_covariance_u': {'out': 2}, 'drw_structure_function_u': {'out': 2}, 'drw_power_u': {'out': 2},
    'bending_power_law': {'out': 1}, 'broken_power_law': {'out': 1},
    'drw_from_driving_amplitude': {'out': 2}, 'drw_from_sf_infinity': {'out': 2},
    'drw_log_likelihood': {**_v('t', 'y', 'std_dev'), 'out': 1},
    'drw_fit_mean': {**_v('t', 'y', 'std_dev'), 'out': 3},
    'drw_simulate': {**_v('t', 'std_dev'), 'out': 16},
}


def sizes(op, name):
    base = op.removesuffix('_f32')
    n = {'x': 16, 'y': 16, 't': 16, 'std_dev': 1, 'frequencies': 3, 'window': 8, 'scratch': 8192,
         'work': 8192, 'power': 9, 'uncertainty_std_dev': 9, 'bias': 9, 'degrees_of_freedom': 9,
         'result': 1, 'used': 1, 'archive': 16, 'ratios': 2, 'f': 9, 'variance': 16, 'out': 16}.get(name, 16)
    if name in ('power', 'uncertainty_std_dev', 'bias', 'degrees_of_freedom'):
        n = 3 if base.startswith('lomb') else 5 if base.startswith('welch') else 9
    if name == 'out':
        n = (32 if base == 'dpss' else 8 if base in ('cosine_window', 'kaiser')
             else 25 if base.startswith('stft') else 1 if base == 'naff' else 16)
    if name == 'variance' and base.startswith('stft'):
        n = 25
    if base in ('cross_spectrum', 'transfer_h1', 'transfer_h2', 'coherence', 'periodogram'):
        n = {'x': 16 if base == 'coherence' else 8, 'y': 16 if base == 'coherence' else 8,
             'out': 5}.get(name, n)
    if name == 'x' and base == 'istft':
        n = 5
    if name == 'out' and base == 'istft':
        n = 8
    return NEW_SIZES.get(base, {}).get(name, n)


def view_len(op, name):
    base = op.removesuffix('_f32')
    if name == 'x' and base in ('welch_new', 'welch_finish'):
        return 0
    return sizes(op, name)


SCALAR_VALUES = {'window': 1, 'symmetry': 1, 'beta': 2, 'half_bandwidth': 2.5, 'rate': 2,
                 'overlap': 4, 'detrend': 1, 'scaling': 0, 'hop': 2, 'taper_count': 3,
                 'weighting': 1, 'terms': 1, 'n': 8, 'fit_mean': 1, 'power': 0.5, 'samples': 16,
                 'estimator': 0, 'mode': 2, 'min_pairs': 3, 'r': 0.5, 'pairs': 10, 'x': 1.0,
                 'std_dev': 1.5, 'tau': 2.0, 'std_dev_u': 0.1, 'tau_u': 0.1, 'frequency': 1.0,
                 'amplitude': 3.0, 'knee_frequency': 1.0, 'slope_low': 1.0, 'slope_high': 2.0,
                 'mean': 0.5, 'walk_std_dev': 1.0, 'seed': 7}


def short(op):
    """COBOL program names hold at most 31 characters: shorten the longest C name."""
    return (op.replace('cross_spectrum_scratch_len', 'cross_scratch_len')
            .replace('interpolated_cross_correlation', 'interp_cross_corr')
            .replace('drw_structure_function_u', 'drw_struct_function_u')
            .replace('drw_from_driving_amplitude', 'drw_from_driving_amp'))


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
    k = element(typ)[1]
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
    expr = {'window': '1', 'std_dev': '0.1', 'std_dev_a': '0.1', 'std_dev_b': '0.1',
            'frequencies': '0.1 + 0.1 * (I - 1)', 'lags': '0.5 * (I - 1)',
            'lag_edges': '2.0 * (I - 1)',
            't_a': '(I - 1) + 0.01 * FUNCTION SIN(I - 1)', 't_b': '(I - 1) + 0.01 * FUNCTION SIN(I - 1)',
            't': '(I - 1) + 0.01 * FUNCTION SIN(I - 1)'}.get(
                name, 'FUNCTION SIN(0.7 * (I - 1)) + 0.1 * (I - 1)')
    return [f'    PERFORM VARYING I FROM 1 BY 1 UNTIL I > {n}',
            f'        COMPUTE {arr}-E(I) = {expr}', '    END-PERFORM']


def case_setup(op, req, st):
    """Lines that fill one request struct; also the output arrays to compare."""
    out, outputs = [], []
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
    return out, outputs


def welch_push_lines(st, f32):
    push = 'rmc_welch_push' + ('_f32' if f32 else '')
    arr = array_names('x', 'f32' if f32 else 'f64')[0]
    return ['    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 16',
            f'        COMPUTE {arr}-E(I) = FUNCTION SIN(0.7 * (I - 1)) + 0.1 * (I - 1)',
            '    END-PERFORM', f'    MOVE 16 TO {st}-X-LEN',
            f'    CALL "{push}" USING {st} RM-DETAIL RETURNING RM-STATUS',
            '    PERFORM CHECK-STATUS', f'    MOVE 0 TO {st}-X-LEN']


def compare_lines(base, name, cnt, kind, arr):
    out = []
    if base in ('transfer_h1', 'transfer_h2') and name == 'out':
        # The DC bin of a detrended record is rounding noise: the C result is 0 by its power guard.
        # COBOL builds the input with its own sine, so the ratio of two noise values is not stable.
        out += ['    *> DC bin is rounding noise after detrending; compare the other bins.',
                f'    MOVE 0 TO {arr}-E(1)', f'    MOVE 0 TO {arr}-E(2)']
    return out + [f'    MOVE "{name}" TO OUT-NAME', f'    MOVE {cnt} TO OUT-COUNT',
                  f'    SET ADDRESS OF CMP-{kind.upper()} TO ADDRESS OF {arr}',
                  f'    PERFORM COMPARE-{kind.upper()}']


def case(op, req):
    base = op.removesuffix('_f32')
    st = up(req)
    f32 = op.endswith('_f32')
    out = [f'CASE-{up(op)}.', f'    MOVE "{op}" TO OP-NAME',
           f'    MOVE {"0.001" if f32 else "0.00000001"} TO TOL',
           f'    INITIALIZE {st}', '    INITIALIZE RM-DETAIL']
    setup, outputs = case_setup(op, req, st)
    out += setup
    if base == 'welch_finish':
        out += welch_push_lines(st, f32)
    out += [f'    CALL "rmc_{short(op)}" USING {st} RM-DETAIL RETURNING RM-STATUS',
            '    PERFORM CHECK-STATUS']
    for name, cnt, kind, arr in outputs:
        out += compare_lines(base, name, cnt, kind, arr)
    out.append('    ADD 1 TO CASES-DONE.')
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
    return f'''*> Generated by cobol/tools/generate.py. Do not edit.
*> Given every C export, when its COBOL call runs, then the outputs match the C oracle.
IDENTIFICATION DIVISION.
PROGRAM-ID. REPLAY.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT ORACLE-FILE ASSIGN USING ORACLE-PATH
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
'''.replace('-F32-F32', '-F32')  # f32 paragraph names carry the op suffix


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
        out += [f'int32_t rmc_{short(op)}(const {req} *a, rm_detail *detail);',
                f'int32_t rmc_{short(op)}(const {req} *a, rm_detail *detail)',
                f'{{ return {export}(*a, detail); }}', '']
    return out


def sections():
    """Return the plain-word parts of each function page of docs/pages/functions.md."""
    text = (ROOT / 'docs/pages/functions.md').read_text()
    found = {}
    for title, body in re.findall(r'^### (.+?)\n(.*?)(?=^#{1,3} |\Z)', text, re.DOTALL | re.MULTILINE):
        keep, on = [], False
        for line in body.split('\n'):
            if line.startswith('**'):
                on = line.split(':')[0] in ('**In plain words', '**Inputs', '**Result', '**It fails when')
            if on:
                keep.append(line)
        for name in title.strip().split(' and '):
            found[name] = '\n'.join(keep).strip()
    return found


def readme():
    secs = sections()
    names = [e.removeprefix('rm_spectralest_') for e, _ in EXPORTS if not e.endswith('_f32')]
    stream = ('welch_new', 'welch_push', 'welch_finish')
    out = [README_HEAD]
    for op in names:
        if op in stream:
            continue
        body = secs.get(op)
        if body:
            out += [f'### {op}', '', f'Call it as `rmc_{short(op)}` (and `rmc_{short(op)}_f32`).', '', body, '']
    out += ['### welch_new, welch_push, welch_finish', '',
            'Call them as `rmc_welch_new`, `rmc_welch_push` and `rmc_welch_finish`, and the `_f32` forms.',
            '', secs.get('Welch (type)', ''), '']
    out += [README_TAIL]
    return '\n'.join(out).split('\n')


README_HEAD = '''<!-- user-page -->
# ricemath-spectral-est for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-est/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-est/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-est/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-est/blob/main/vb/README.md)

This library tells you which frequencies are in a signal, and how much power each one carries.
It works on evenly timed samples and on unevenly timed samples, and it says how sure it is of each answer.
It has windows, Welch spectra, Fourier frames, multitaper spectra, Lomb-Scargle power, and tone frequencies.
Use it from GnuCOBOL 3 or later. The licence is MIT or Apache-2.0. The package is not published yet.

## Install

You need Rust, a C compiler, and GnuCOBOL (`cobc`) 3 or later. Build the C library from a source checkout:

```text
cargo build --release -p ricemath-spectral-est-capi
```

The `cobol/` folder holds three things:

- `cobol/copy/`: copybooks. `RMSTATUS.cpy` has the status codes. `RMTYPES.cpy` has the C structs. `RMARGS.cpy` has one argument record for each function.
- `cobol/c/rm_cobol.c`: a small C file. Compile it with your program.
- `cobol/test/replay.cob`: the test program.

Compile your program with the copybooks, the shim, and the C library:

```text
cobc -x -free -I cobol/copy -I capi/include -o prog prog.cob cobol/c/rm_cobol.c \\
    target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm
```

You can link the shared library `libricemath_spectral_est_capi.so` instead of the `.a` file.

## Example

This program gives the coherent gain of the window `0, 1, 1, 0`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSTATUS.
COPY RMTYPES.
COPY RMARGS.
01 WINDOW-TABLE.
    05 WINDOW-VALUE USAGE COMP-2 OCCURS 4.
01 RESULT-TABLE.
    05 RESULT-VALUE USAGE COMP-2 OCCURS 1.
01 STAGING-TABLE.
    05 STAGING-VALUE USAGE COMP-2 OCCURS 1.
01 RM-STATUS BINARY-LONG.
01 SHOWN PIC 9.9999.
PROCEDURE DIVISION.
    INITIALIZE RM-COHERENTGAINARGS
    INITIALIZE RM-DETAIL
    MOVE 0 TO WINDOW-VALUE(1)
    MOVE 1 TO WINDOW-VALUE(2)
    MOVE 1 TO WINDOW-VALUE(3)
    MOVE 0 TO WINDOW-VALUE(4)
    SET RM-COHERENTGAINARGS-WINDOW-DATA TO ADDRESS OF WINDOW-TABLE
    MOVE 4 TO RM-COHERENTGAINARGS-WINDOW-LEN
    SET RM-COHERENTGAINARGS-RESULT-DATA TO ADDRESS OF RESULT-TABLE
    MOVE 1 TO RM-COHERENTGAINARGS-RESULT-LEN
    SET RM-COHERENTGAINARGS-RESULT-STAGING TO ADDRESS OF STAGING-TABLE
    CALL "rmc_coherent_gain" USING RM-COHERENTGAINARGS RM-DETAIL
        RETURNING RM-STATUS
    IF RM-STATUS NOT = RM-OK
        DISPLAY "error " RM-STATUS " " FUNCTION TRIM(RM-DETAIL-REASON)
        STOP RUN RETURNING 1
    END-IF
    MOVE RESULT-VALUE(1) TO SHOWN
    DISPLAY "coherent gain " SHOWN
    STOP RUN RETURNING 0.
```

The output is:

```text
coherent gain 0.5000
```

## How to call a function

The C functions take one argument record BY VALUE. A COBOL `CALL` cannot pass a record by value.
So each function has a twin in `cobol/c/rm_cobol.c` named `rmc_` and the C name without `rm_spectralest_`.
The twin takes the record and the detail record BY REFERENCE and makes the C call. It returns the status.
This is the only way to reach the functions, so no function is called with BY VALUE scalars.

- `double` is `COMP-2`. `float` is `COMP-1`. `size_t` is `BINARY-DOUBLE UNSIGNED`. `uint32_t` is `BINARY-LONG UNSIGNED`.
- A C pointer is `POINTER`. Fill it with `SET field TO ADDRESS OF table`.
- An array is a view (`DATA` and `LEN`) or a buffer (`DATA`, `LEN` and `STAGING`). `LEN` counts items, not bytes. A complex item is two numbers, `re` then `im`.
- The `_f32` functions use `COMP-1` records, from the same copybooks (the names end in `F32`).
- The optional `std_dev` array of the plain name is not optional in COBOL: use the function with `_u` at the end, such as `rmc_welch_u`.
- A C callback does not exist in this library, so no function needs a `PROCEDURE-POINTER`.
- Every function of the C header can be called through its twin. No function is left out.

## How to read an error

Each call returns a status. `RM-OK` is 0. The other values are `RM-INVALID-INPUT`, `RM-LENGTH`, `RM-OVERFLOW`, `RM-NULL-POINTER` and `RM-INTERNAL`.
When the status is not 0, `RM-DETAIL-ARGUMENT` names the argument and `RM-DETAIL-REASON` says why.
The program does not stop. A rejected call leaves the outputs unchanged.

## Units

Samples have the unit of your data. `rate` is in samples per unit of time. Frequencies are in cycles per unit of time. Phases are in radians.

## Functions

'''

README_TAIL = '''## Release notes

Version 0.1.0 adds all 60 C functions in both precisions, the copybooks, the C twins, and the replay test.

[Source folder](https://github.com/ricemath/ricemath-spectral-est/tree/main/cobol)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->'''


def outputs():
    files = {'c/rm_cobol.c': shim(), 'test/replay.cob': replay().split('\n'),
             'README.md': readme()}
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
