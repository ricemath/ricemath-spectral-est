function [out, err] = drw_from_driving_amplitude(amplitude, tau)
%DRW_FROM_DRIVING_AMPLITUDE Call drw_from_driving_amplitude of the C library.
%   out = ricemath.spectralest.drw_from_driving_amplitude(amplitude, tau)
%   [out, err] = ricemath.spectralest.drw_from_driving_amplitude(amplitude, tau) gives the C status in err
%   and does not throw for a C status (err is [] on success).
%
%   Slice inputs are real vectors (complex vectors where the C type is complex).
%   A scalar input is one real number. An empty vector is allowed where the
%   Rust function allows an empty slice. Single inputs are converted to double.
%     amplitude - real number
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
  [out, err] = ricemath_spectralest_call(1, 'drw_from_driving_amplitude', amplitude, tau);
else
  out = ricemath_spectralest_call(1, 'drw_from_driving_amplitude', amplitude, tau);
end
end
