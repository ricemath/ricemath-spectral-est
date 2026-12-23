function varargout = ricemath_spectralest_call(name, varargin)
%RICEMATH_SPECTRALEST_CALL Call one function of the MEX gateway by name.
%   result = ricemath_spectralest_call(name, input, ...)
%
%   The wrappers of ricemath.spectralest call this function. The MEX file
%   ricemath_spectralest_mex does the work in the C library.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_spectralest_mex(name, varargin{:});
end
