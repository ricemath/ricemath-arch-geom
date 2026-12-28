<?php

declare(strict_types=1);

namespace RiceMath\ArchGeom;

/** The kind of an error. The numbers are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NotFinite = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    case BadStdDev = 6;
    case BadCorrelation = 7;
    case Unavailable = 8;
    /** The C library could not be loaded. */
    case LoadFailed = -1;
}
