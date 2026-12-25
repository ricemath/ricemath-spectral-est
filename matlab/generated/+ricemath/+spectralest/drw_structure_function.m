function [out, err] = drw_structure_function(x, std_dev, tau)
%DRW_STRUCTURE_FUNCTION Call drw_structure_function of the C library.
%   out = ricemath.spectralest.drw_structure_function(x, std_dev, tau)
%   [out, err] = ricemath.spectralest.drw_structure_function(x, std_dev, tau) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     x - real number
%     std_dev - real number
%     tau - real number
%
%   Outputs are column vectors; a matrix has one column for each taper or frame;
%   a variance output has the columns real, imaginary and covariance. The buffer
%   sizes follow docs/c-api.md and need no scratch argument.
%
%   Errors: ricemath:spectralest:invalid_input, :length, :overflow,
%   :null_pointer and :internal, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
if nargout > 1
  [out, err] = ricemath_spectralest_call(1, 'drw_structure_function', x, std_dev, tau);
else
  out = ricemath_spectralest_call(1, 'drw_structure_function', x, std_dev, tau);
end
end
