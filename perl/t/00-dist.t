#!/usr/bin/env perl

use strict;
use warnings;

use Carp       qw(croak);
use File::Find qw(find);
use FindBin    qw($RealBin);

# Load at runtime so perl -c also works when the optional test dependency is absent.
require Test2::V0;
Test2::V0->import();

require Math::RiceMath::ArchGeom;
pass('module loads');

my $dist = "$RealBin/..";
open my $manifest_fh, '<', "$dist/MANIFEST" or croak "Cannot read MANIFEST: $!";
my @manifest = <$manifest_fh>;
close $manifest_fh or croak "Cannot close MANIFEST: $!";
chomp @manifest;
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $name = $File::Find::name;
            $name =~ s{\A\Q$dist/\E}{}xms;
            return if $name =~ m{\A(?:blib/|Math-RiceMath-ArchGeom-[^/]+/)}xms;
            my $metadata = qr/(?:META\.(?:yml|json)|MYMETA\.[^\/]+)/xms;
            my $build    = qr/(?:Makefile(?:\.old)?|pm_to_blib)/xms;
            my $archive  = qr/Math-RiceMath-ArchGeom-[^\/]+\.tar\.gz/xms;
            return if $name =~ /\A(?:$metadata|$build|$archive)\z/xms;
            push @files, $name;
            return;
        },
    },
    $dist,
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists exactly every dist file' );
for my $name (@manifest) {
    ok( -f "$dist/$name", "MANIFEST entry exists: $name" );
}

if ( -f "$dist/../Cargo.toml" ) {
    open my $cargo_fh, '<', "$dist/../Cargo.toml" or croak "Cannot read Cargo.toml: $!";
    my $cargo = do { local $/ = undef; <$cargo_fh> };
    close $cargo_fh or croak "Cannot close Cargo.toml: $!";
    my ($version) = $cargo =~ /^version \s* = \s* " ([^"]+) " /xms;
    my $perl_version = $Math::RiceMath::ArchGeom::VERSION;
    $perl_version =~ s/\Av//xms;
    is( $perl_version, $version, 'version matches Cargo.toml' );
}
is( scalar @Math::RiceMath::ArchGeom::EXPORT_OK, 64, 'both precisions of 32 functions exported' );
done_testing();
