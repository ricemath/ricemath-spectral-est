# ricemath-spectral-est for Java

Spectrum estimation with stated statistics. The jar holds the C library for each platform. You do not install a C library.

Java 22 or later is needed. Start the program with `--enable-native-access=ALL-UNNAMED`.

## Maven

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-spectral-est</artifactId>
  <version>0.0.0</version>
</dependency>
```

## Gradle

```groovy
implementation 'com.ricemath:ricemath-spectral-est:0.0.0'
```

## Platforms

The jar holds `native/<os>-<arch>/<file>` for these platforms:

- linux-x86_64
- linux-aarch64
- macos-x86_64
- macos-aarch64
- windows-x86_64
- windows-aarch64

The loader copies the file to a private temporary folder, loads it, and removes it when the process ends.
On any other platform the loader gives an error that names the platform. Then set the system property
`ricemath.spectral-est.lib` (or the environment variable `RICEMATH_SPECTRAL_EST_LIB`) to the path of your own build of the C library.
