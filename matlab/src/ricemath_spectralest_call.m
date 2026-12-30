function varargout = ricemath_spectralest_call(first, varargin)
    % RICEMATH_SPECTRALEST_CALL Call one function of the MEX gateway by name.
    %   result = ricemath_spectralest_call(name, input, ...)
    %   [out1, ..., err] = ricemath_spectralest_call(n_out, name, input, ...)
    %
    %   The wrappers of ricemath.spectralest call this function. The MEX file
    %   ricemath_spectralest_mex does the work in the C library.
    %
    %   With n_out function outputs, a call with more than n_out outputs never
    %   throws for a C status: the outputs are [] and the last output is a struct
    %   err with status, kind_name, message, argument and reason. On success err
    %   is []. Without that extra output the call throws the error of the MEX file
    %   (identifier ricemath:spectralest:<kind name>).
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if ischar(first)
        [varargout{1:max(nargout, 1)}] = ricemath_spectralest_mex(first, varargin{:});
        return
    end
    n_out = first;
    name = varargin{1};
    args = varargin(2:end);
    if nargout <= n_out
        [varargout{1:max(nargout, 1)}] = ricemath_spectralest_mex(name, args{:});
        return
    end
    varargout = cell(1, nargout);
    varargout{nargout} = [];
    try
        [outs{1:n_out}] = ricemath_spectralest_mex(name, args{:});
        varargout(1:n_out) = outs;
    catch caught
        prefix = 'ricemath:spectralest:';
        if ~strncmp(caught.identifier, prefix, numel(prefix))
            rethrow(caught);
        end
        varargout{nargout} = error_struct(caught);
    end
end

function err = error_struct(caught)
    % ERROR_STRUCT Build the err struct of an error of the MEX file.
    kinds = {'ok', 'invalid_input', 'length', 'overflow', 'null_pointer', 'internal'};
    kind = caught.identifier(numel('ricemath:spectralest:') + 1:end);
    status = find(strcmp(kinds, kind)) - 1;
    if isempty(status)
        status = numel(kinds) - 1;
        kind = 'internal';
    end
    message = regexprep(caught.message, '^ricemath_spectralest_mex: ', '');
    split = strfind(message, ': ');
    argument = '';
    reason = message;
    if ~isempty(split)
        argument = message(1:split(1) - 1);
        reason = message(split(1) + 2:end);
    end
    err = struct('status', status, 'kind_name', kind, 'message', message, ...
                 'argument', argument, 'reason', reason);
end
