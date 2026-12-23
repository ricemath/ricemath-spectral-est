function v = version()
%VERSION Version text of the C library that the MEX gateway binds.
%   v = ricemath.spectralest.version()
%
%   Copyright (c) 2026 Kevin J. Rice
v = ricemath_spectralest_call('version');
end
