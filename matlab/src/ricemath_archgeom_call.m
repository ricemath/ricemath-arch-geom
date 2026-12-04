function [result, err] = ricemath_archgeom_call(outputs, name, varargin)
%RICEMATH_ARCHGEOM_CALL  Translate caller-owned C errors for public wrappers.
    [result, err] = ricemath_archgeom_mex(name, varargin{:});
    if isempty(err)
        return
    end
    if strcmp(err.kind_name, 'invalid_input')
        err.message = ['invalid input ', err.field, ': ', err.reason];
    elseif strcmp(err.kind_name, 'not_finite')
        err.message = 'the result is not finite in the type';
    else
        err.message = [err.kind_name, ': ', err.field, ': ', err.reason];
    end
    if outputs < 2
        error(['ricemath:archgeom:', err.kind_name], '%s', err.message);
    end
end
