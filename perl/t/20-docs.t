package main;

use strict;
use warnings;
use Test2::V0;
use Carp    qw(croak);
use FindBin qw($Bin);
use File::Spec;

use Math::RiceMath::SpectralEst;

my $dist = File::Spec->catdir( $Bin,  File::Spec->updir );
my $root = File::Spec->catdir( $dist, File::Spec->updir );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close: $!";
    return $text;
}

my $script_path = File::Spec->catfile( $dist, 'examples', 'example.pl' );
my $doc         = slurp( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $script      = slurp($script_path);

# Run the example with the same library path and the same module path as this test.
my $lib = File::Spec->catdir( $dist, 'lib' );
open my $pipe, '-|', $^X, "-I$lib", $script_path or croak "run: $!";
my $actual = do { local $/ = undef; <$pipe> };
my $closed = close $pipe;
ok( $closed, 'the example exits with 0' );

my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ m{\Q$marker\E\s*```text\n(.*?)```}xms;
ok( defined $expected, 'the document has the marker and a text block' ) or croak 'no marker';

my @got  = split /\n/xms, $actual;
my @want = split /\n/xms, $expected;
for my $i ( 0 .. ( @got > @want ? $#got : $#want ) ) {
    my $g = $got[$i];
    my $w = $want[$i];
    $g = '<missing>' if !defined $g;
    $w = '<missing>' if !defined $w;
    is( $g, $w, "output line @{[ $i + 1 ]} equals the document" );
}

my ($block) = $doc =~ m{```perl\n(.*?)```}xms;
is( $block, $script, 'the perl block equals the script' );

for my $name (@Math::RiceMath::SpectralEst::EXPORT_OK) {
    like( $doc, qr/\b\Q$name\E\b/xms, "the document names $name" );
}

done_testing;

1;
