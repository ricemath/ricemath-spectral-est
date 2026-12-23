package main;

use strict;
use warnings;
use Test2::V0;
use File::Find;
use File::Spec;
use FindBin qw($Bin);
use Carp    qw(croak);

my $dist = File::Spec->catdir( $Bin,  File::Spec->updir );
my $root = File::Spec->catdir( $dist, File::Spec->updir );

my @found;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            push @found, File::Spec->abs2rel( $_, $dist );
        },
    },
    $dist
);
@found
    = sort grep { !m{\Ablib/.*\.o\z}xms && !m{\A(?:blib|Makefile\z|pm_to_blib|MYMETA)}xms } @found;
s{\\}{/}gxms for @found;

open my $fh, '<', File::Spec->catfile( $dist, 'MANIFEST' ) or croak "MANIFEST: $!";
my @listed = sort grep {length} map {s/\s+\z//xmsr} <$fh>;
close $fh or croak "close: $!";

is( \@found, \@listed, 'every file of perl/ is in MANIFEST and every line exists' );

open my $cfh, '<', File::Spec->catfile( $root, 'Cargo.toml' ) or croak "Cargo.toml: $!";
my $cargo;
while ( my $line = <$cfh> ) {
    if ( $line =~ m{\Aversion\s*=\s*"([^"]+)"}xms ) { $cargo = $1; last }
}
close $cfh or croak "close: $!";

ok( lives { require Math::RiceMath::SpectralEst }, 'the module loads' );
is( $Math::RiceMath::SpectralEst::VERSION, $cargo, 'VERSION equals Cargo.toml' );

done_testing;

1;
