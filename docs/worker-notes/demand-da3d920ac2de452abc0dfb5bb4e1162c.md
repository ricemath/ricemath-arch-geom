I will extend the existing ctypes factory for shade, stair, and volume.
I will check the C exports and add missing exports through the existing generator if needed.
I will add bit-level regression tests and error-detail checks, then run lint and the project gate.
The index is empty; direct reads show four missing C exports and a fixed part-1 function table.
Added initial missing-function tests before implementation; now extending the factory and C ABI.
