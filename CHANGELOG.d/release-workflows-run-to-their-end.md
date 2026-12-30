## Release workflows run to their end (unreleased)

- maven.yml: every job that uses Java installs Temurin 25 with setup-java and uses its `$JAVA_HOME`.
- cpan.yml: the tag and the tarball are compared with the v taken from both; the tarball name is taken with `basename`; the Perl packages go to a local library with PERL5LIB set in GITHUB_ENV.
- A test reads the workflows: each `$LIB_` name is defined, `cpanm` and `pytest` are installed earlier, and each Java job has setup-java. No other fault was found in release.yml, npm.yml, wheels.yml or nuget.yml.
