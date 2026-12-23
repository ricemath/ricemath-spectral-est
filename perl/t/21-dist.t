package main;

use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use Cwd        qw(getcwd);
use File::Copy qw(copy);
use File::Find;
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);

my $dist = File::Spec->catdir( $Bin, File::Spec->updir );

my $make      = 'make';
my $have_make = grep { -x File::Spec->catfile( $_, $make ) } File::Spec->path;
plan skip_all => 'make is not installed' if !$have_make;

# Copy perl/ to a temporary folder outside the tree, so the tree stays clean.
my $tmp  = tempdir( CLEANUP => 1 );
my $copy = File::Spec->catdir( $tmp, 'perl' );
find(
    {   no_chdir => 1,
        wanted   => sub {
            my $rel = File::Spec->abs2rel( $_, $dist );
            my $to  = File::Spec->catfile( $copy, $rel );
            if   ( -d $_ ) { make_path($to) }
            else           { copy( $_, $to ) or croak "copy $_: $!" }
        },
    },
    $dist
);

my $start = getcwd();
chdir $copy or croak "chdir: $!";
my $perl = $^X;
for my $step (
    [ "\"$perl\" Makefile.PL", 'perl Makefile.PL' ],
    [ "$make distcheck",       'make distcheck' ],
    [ "$make dist",            'make dist' ]
    )
{
    my ( $cmd, $label ) = @{$step};
    open my $pipe, '-|', "$cmd 2>&1" or croak "run: $!";
    my $out = do { local $/ = undef; <$pipe> };
    ok( close($pipe), "$label works" ) or diag $out;
}
my @tar = glob 'Math-RiceMath-SpectralEst-*.tar.gz';
is( scalar @tar, 1, 'make dist wrote one tarball' );
chdir $start or croak "chdir: $!";

done_testing;

1;
