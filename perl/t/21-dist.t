#!/usr/bin/env perl
use strict;
use warnings;
use Carp       qw(croak);
use Cwd        qw(getcwd);
use File::Copy qw(copy);
use File::Find qw(find);
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($RealBin);

require Test2::V0;
Test2::V0->import();

my ($make) = grep { -f $_ && -x _ }
    map { File::Spec->catfile( $_, 'make' ) } File::Spec->path();
plan( skip_all => 'make is not installed; cannot check distribution' ) if !$make;

my $source    = File::Spec->rel2abs("$RealBin/..");
my $temporary = tempdir( 'archgeom-perl-dist-XXXXXXXX', DIR => File::Spec->tmpdir(), CLEANUP => 1 );
find(
    {   no_chdir => 1,
        wanted   => sub {
            my $relative    = File::Spec->abs2rel( $File::Find::name, $source );
            my $destination = File::Spec->catfile( $temporary, $relative );
            if ( -d $File::Find::name ) {
                make_path($destination);
            }
            else {
                copy( $File::Find::name, $destination ) or croak "Cannot copy $relative: $!";
            }
            return;
        },
    },
    $source,
);
my $original = getcwd();
chdir $temporary or croak "Cannot enter temporary copy: $!";
for my $command (
    [ $^X,   'Makefile.PL' ],
    [ $make, '-j', '2', 'distcheck' ],
    [ $make, '-j', '2', 'dist' ]
    )
{
    open my $pipe, '-|', @{$command} or croak "Cannot start @{$command}: $!";
    my $output  = do { local $/ = undef; <$pipe> };
    my $success = close $pipe;
    ok( $success, "@{$command} succeeds in temporary copy" ) or diag( $output // q{} );
}
require Archive::Tar;
my @tarballs = glob '*.tar.gz';
is( scalar @tarballs, 1, 'one distribution tarball created' );
if (@tarballs) {
    my $archive = Archive::Tar->new( $tarballs[0], 1 );
    for my $name (qw(examples/example.pl t/20-docs.t t/21-dist.t)) {
        my @matches = grep {m{\A[^/]+/\Q$name\E\z}xms} $archive->list_files();
        is( scalar @matches, 1, "tarball includes $name" );
    }
}
chdir $original or croak "Cannot restore working directory: $!";
done_testing();
