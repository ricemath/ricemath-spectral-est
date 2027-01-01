"""Generate ISO C layouts and array calls from the repository header only."""
import re
import runpy
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CAPI = runpy.run_path(str(ROOT / 'tools/gen_capi.py'))
# The forms of this language come with its own task.
HEADER = CAPI['binding_header']()
STRUCTS = {}
for body, name in re.findall(r'typedef struct \{([^{}]+)\}\s*(\w+);', HEADER):
    fields = []
    for declaration in body.split(';'):
        declaration = declaration.strip()
        if not declaration:
            continue
        typ, names = declaration.rsplit(' ', 1)
        # Comma-separated scalar members have a single leading type.
        match = re.fullmatch(r'(double|float) (.+)', declaration)
        if match:
            typ, names = match.groups()
        for field in names.split(','):
            fields.append((typ, field.strip()))
    STRUCTS[name] = fields
EXPORTS = re.findall(r'int32_t (rm_spectralest_\w+)\((\w+) a, rm_detail \*detail\);', HEADER)


def ftype(typ):
    """Map one C scalar or record to its interoperable Fortran type."""
    return {'double': 'real(RM_REAL_KIND)', 'float': 'real(RM_REAL_KIND)',
            'size_t': 'integer(c_size_t)', 'uint32_t': 'integer(c_int32_t)',
            'int32_t': 'integer(c_int32_t)', 'uint64_t': 'integer(c_int64_t)', 'uint8_t': 'character(kind=c_char)'}.get(typ, f'type({typ})')


def element(typ):
    """Get a view or buffer element type."""
    suffix = typ.replace('rm_buffer_', '').replace('rm_view_', '')
    return {'f64': 'double', 'f32': 'float', 'usize': 'size_t', 'u64': 'uint64_t'}.get(suffix, 'rm_' + suffix)


def lines_call(prefix, args, ending=')'):
    """Use short continuation lines for portable free-form source."""
    lines = [prefix]
    for i, arg in enumerate(args):
        item = arg + (', ' if i < len(args)-1 else ending)
        if len(lines[-1]) + len(item) > 100:
            lines[-1] += '&'
            lines.append('    ')
        lines[-1] += item
    return lines


EXPORTS_ALL = EXPORTS
EXPORTS = [(e, r) for e, r in EXPORTS_ALL if not e.endswith('_f32')]
OTHER_REQUEST = dict(zip((r for _, r in EXPORTS),
                             (r for e, r in EXPORTS_ALL if e.endswith('_f32')), strict=True))

def fixed_double(request, field):
    """Keep fields that use double storage in both C precisions."""
    other = {name: typ for typ, name in STRUCTS.get(OTHER_REQUEST.get(request, ''), [])}
    return other.get(field) == 'rm_buffer_f64'


SHARED = {'rm_detail', 'rm_view_usize', 'rm_buffer_usize', 'rm_view_u64', 'rm_buffer_u64'}
SINGLE = {r for e, r in EXPORTS_ALL if e.endswith('_f32')}
SINGLE |= {n for n in STRUCTS if n.endswith('_f32')}
code = []
for name, fields in STRUCTS.items():
    if name in SINGLE:
        continue
    if name in SHARED:
        continue
    code += [f'  type, bind(C), public :: {name}']
    for typ, field in fields:
        if '*' in typ or field.startswith('*'):
            code += [f'    type(c_ptr) :: {field.lstrip("*")}']
        else:
            field = re.sub(r'\[(\d+)\]', r'(\1)', field)
            kind = 'type(RM_DOUBLE_BUFFER)' if fixed_double(name, field) else ftype(typ)
            code += [f'    {kind} :: {field}']
    code += [f'  end type {name}']
code += ['  interface']
for export, request in EXPORTS:
    code += ['    ! C ABI rule: use initialized, disjoint buffers and separate staging arrays.',
             '    ! Errors return status and detail. The process continues.',
             f'    ! Tested by test/replay.F90, case_{export.removeprefix("rm_spectralest_")}.']
    code += [f'    function {export}(a, detail) bind(C) result(status)',
             '      import', f'      type({request}), value :: a',
             '      type(rm_detail), intent(out) :: detail',
             '      integer(c_int32_t) :: status', f'    end function {export}']
code += ['  end interface']
for export, _ in EXPORTS:
    code += [f'  public :: {export}, {export.removeprefix("rm_spectralest_")}']
declarations = code
code = []
# Every core array wrapper has the same order as the header, followed by detail.
# Facades put optional uncertainty arguments after detail.
FACADE = {'welch', 'stft', 'analytic_signal', 'multitaper', 'tone_frequency', 'lomb_scargle'}
for export, request in EXPORTS:
    op = export.removeprefix('rm_spectralest_')
    base = op.removesuffix('_f32')
    fields = STRUCTS[request]
    name = op + '_values' if base in FACADE else op
    args = [field for _, field in fields] + ['detail']
    code += [f'  ! Call {export}. Return its status and argument detail; never stop.',
             '  ! Rule: array lengths and units follow the C header; errors leave buffers unchanged.',
             f'  ! Tested example: test/replay.F90, case_{op}. See README.md for inputs.']
    code += lines_call(f'  function {name}(', args, ') result(status)')
    for typ, field in fields:
        if typ.startswith(('rm_view_', 'rm_buffer_')):
            intent = 'inout' if typ.startswith('rm_buffer_') else 'in'
            opt = ', optional' if base == 'lomb_scargle_fast' and field == 'std_dev' else ''
            kind = 'real(c_double)' if fixed_double(request, field) else ftype(element(typ))
            code += [f'    {kind}, contiguous, target{opt}, intent({intent}) :: {field}(:)']
        else:
            code += [f'    {ftype(typ)}, intent(in) :: {field}']
    code += ['    type(rm_detail), intent(out) :: detail', '    integer(c_int32_t) :: status',
             f'    type({request}) :: args']
    if base == 'lomb_scargle_fast':
        code += [f'    {ftype("float" if op.endswith("f32") else "double")}, target :: unit_weight(1)']
    for typ, field in fields:
        if typ.startswith('rm_buffer_'):
            kind = 'real(c_double)' if fixed_double(request, field) else ftype(element(typ))
            code += [f'    {kind}, target :: stage_{field}(size({field}))']
    for typ, field in fields:
        if typ.startswith(('rm_view_', 'rm_buffer_')):
            if base == 'lomb_scargle_fast' and field == 'std_dev':
                code += ['    unit_weight = 1', '    args%std_dev%data = c_loc(unit_weight)', '    args%std_dev%len = 1', '    if (present(std_dev)) then']
            record = typ
            if fixed_double(request, field):
                record = 'RM_DOUBLE_BUFFER'
            values = [f'c_loc({field})', f'size({field}, kind=c_size_t)']
            if typ.startswith('rm_buffer_'):
                values += [f'c_loc(stage_{field})']
            code += [f'    args%{field} = {record}(' + ', '.join(values) + ')']
            if base == 'lomb_scargle_fast' and field == 'std_dev':
                code += ['    end if']
        else:
            code += [f'    args%{field} = {field}']
    code += [f'    status = {export}(args, detail)', f'  end function {name}']

# Optional std_dev selects the uncertainty call. The explicit _u call stays available.
for export, request in EXPORTS:
    op = export.removeprefix('rm_spectralest_')
    base = op.removesuffix('_f32')
    if base not in FACADE:
        continue
    suffix = '_f32' if op.endswith('_f32') else ''
    uop = base + '_u' + suffix
    urequest = dict(EXPORTS)['rm_spectralest_' + uop]
    fields = STRUCTS[request]
    ufields = STRUCTS[urequest]
    names = [n for _, n in fields if n != 'std_dev']
    extras = [(t, n) for t, n in ufields if n not in names]
    if base == 'tone_frequency':
        extras += [('rm_buffer_' + ('f32' if suffix else 'f64'), 'frequency_std_dev')]
    code += [f'  ! {base}: optional std_dev selects uncertainty propagation.',
             '  ! Supply each uncertainty output too. Missing outputs return RM_LENGTH.',
             f'  ! Tested example: test/replay.F90, case_{base}_u{suffix}.']
    code += lines_call(f'  function {op}(', names + ['detail'] + [n for _, n in extras], ') result(status)')
    for typ, n in fields:
        if n == 'std_dev':
            continue
        if typ.startswith(('rm_view_', 'rm_buffer_')):
            kind = 'real(c_double)' if fixed_double(request, n) else ftype(element(typ))
            code += [f'    {kind}, contiguous, target, intent({"inout" if "buffer" in typ else "in"}) :: {n}(:)']
        else:
            code += [f'    {ftype(typ)}, intent(in) :: {n}']
    for typ, n in extras:
        if typ.startswith(('rm_view_', 'rm_buffer_')):
            code += [f'    {ftype(element(typ))}, contiguous, target, optional, intent({"inout" if "buffer" in typ else "in"}) :: {n}(:)']
        else:
            code += [f'    {ftype(typ)}, optional, intent(in) :: {n}']
    code += ['    type(rm_detail), intent(out) :: detail', '    integer(c_int32_t) :: status']
    if base == 'tone_frequency':
        code += [f'    type(rm_toneresult_{"f32" if suffix else "f64"}), target :: tone(size(result))']
    if base == 'multitaper':
        code += ['    integer(c_int32_t) :: selected_weighting']
    if base == 'lomb_scargle':
        code += [f'    {ftype("float" if suffix else "double")}, target :: unit_weight(1)']
    code += ['    if (present(std_dev)) then']
    required = [n for _, n in extras if n not in ('std_dev', 'weighting')]
    if base == 'lomb_scargle':
        code += ['      if (.not. present(uncertainty_std_dev) .and. .not. present(bias)) then']
        code += lines_call(f'        status = {op}_values(', [n for _, n in fields] + ['detail'])
        code += ['        return', '      end if']
    if required:
        code += ['      if (' + ' .or. &\n          '.join('.not. present(' + n + ')' for n in required) + ') then',
                 '        status = missing_outputs(detail)', '        return', '      end if']
    if base == 'tone_frequency':
        code += ['      if (size(frequency_std_dev) /= size(result)) then',
                 '        status = missing_outputs(detail)', '        return', '      end if']
    if base == 'multitaper':
        code += ['      selected_weighting = 0', '      if (present(weighting)) selected_weighting = weighting']
    if base == 'tone_frequency':
        code += ['      tone%frequency = 0', '      tone%std_dev = 0']
    uargs = [('tone' if base == 'tone_frequency' and n == 'result' else 'selected_weighting' if n == 'weighting' else n) for _, n in ufields]
    code += lines_call(f'      status = {uop}(', uargs + ['detail'])
    if base == 'tone_frequency':
        code += ['      if (status == RM_OK) then', '        result = tone%frequency',
                 '        frequency_std_dev = tone%std_dev', '      end if']
    code += ['    else']
    if base == 'lomb_scargle':
        code += ['      unit_weight = 1']
    code += lines_call(f'      status = {op}_values(', [('unit_weight' if n == 'std_dev' else n) for _, n in fields] + ['detail'])
    code += ['    end if', f'  end function {op}']
procedures = code
code = []
code += ['  function missing_outputs(detail) result(status)', '    type(rm_detail), intent(out) :: detail',
         '    integer(c_int32_t) :: status', '    detail%kind = RM_LENGTH',
         '    detail%argument = c_null_char', '    detail%reason = c_null_char',
         "    detail%argument(1:7) = ['o','u','t','p','u','t','s']",
         "    detail%reason(1:8) = ['r','e','q','u','i','r','e','d']",
         '    status = RM_LENGTH', '  end function missing_outputs']
common_procedures = code
# Compile the same typed declarations and procedures for both precisions.
pairs = [(a, b) for (a, _), (b, _) in zip(EXPORTS, [(e, r) for e, r in EXPORTS_ALL if e.endswith('_f32')], strict=True)]
pairs += [(a, b) for (_, a), (_, b) in zip(EXPORTS, [(e, r) for e, r in EXPORTS_ALL if e.endswith('_f32')], strict=True)]
pairs = list(dict.fromkeys(pairs))
pairs += [(n, n.replace('_f64', '_f32')) for n in STRUCTS if '_f64' in n]
pairs += [(e.removeprefix('rm_spectralest_'), e.removeprefix('rm_spectralest_')+'_f32') for e, _ in EXPORTS]
pairs += [(n+'_values', n+'_f32_values') for n in sorted(FACADE)]
pairs = [('RM_BUFFER_REAL' if a == 'rm_buffer_f64' else a, b) for a, b in pairs]
macros = ['#define RM_REAL_KIND c_float'] + [f'#define {a} {b}' for a, b in pairs]
reset = ['#undef RM_REAL_KIND'] + [f'#undef {a}' for a, _ in pairs]
common = []
for name in ('rm_detail', 'rm_view_usize', 'rm_buffer_usize', 'rm_view_u64', 'rm_buffer_u64'):
    common += [f'  type, bind(C), public :: {name}']
    for typ, field in STRUCTS[name]:
        if '*' in typ or field.startswith('*'):
            common += [f'    type(c_ptr) :: {field.lstrip("*")}']
        else:
            common += [f'    {ftype(typ)} :: ' + re.sub(r'\[(\d+)\]', r'(\1)', field)]
    common += [f'  end type {name}']
module = ['! Generated by fortran/tools/generate.py from the C header.',
          'module ricemath_spectral_est', '  use, intrinsic :: iso_c_binding',
          '  implicit none', '  private',
          '  integer(c_int32_t), parameter, public :: RM_OK=0, RM_INVALID_INPUT=1, RM_LENGTH=2',
          '  integer(c_int32_t), parameter, public :: RM_OVERFLOW=3, RM_NULL_POINTER=4, RM_INTERNAL=5',
          *common, '#define RM_DOUBLE_BUFFER rm_buffer_f64', '#define RM_REAL_KIND c_double',
          '#define RM_BUFFER_REAL rm_buffer_f64',
          '#include "declarations.inc"', '#include "single.inc"', '#include "declarations.inc"',
          '#include "reset.inc"', 'contains', '#define RM_REAL_KIND c_double', '#define RM_BUFFER_REAL rm_buffer_f64', '#include "procedures.inc"',
          '#include "single.inc"', '#include "procedures.inc"', '#include "reset.inc"',
          *common_procedures, 'end module ricemath_spectral_est']
for filename, lines in (('ricemath_spectral_est.F90', module),
                        ('declarations.inc', declarations), ('procedures.inc', procedures),
                        ('single.inc', ['#include "reset.inc"'] + macros), ('reset.inc', reset)):
    output = '\n'.join(lines) + '\n'
    if filename in ('declarations.inc', 'procedures.inc'):
        output = re.sub(r'\brm_buffer_f64\b', 'RM_BUFFER_REAL', output)
    path = ROOT / 'fortran/src' / filename
    if '--check' in sys.argv:
        if path.read_text() != output:
            raise SystemExit('Fortran bindings differ from header: ' + filename)
    else:
        path.write_text(output)
