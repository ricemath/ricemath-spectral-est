package main;

use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/lib";

use Test2::V0;
use Replay qw(read_results replay_line FUNCTIONS);

my $path = $ENV{RICEMATH_SPECTRAL_EST_RESULTS};
die "RICEMATH_SPECTRAL_EST_RESULTS is not set: it names the fixture results file\n"
    unless defined $path && length $path;

my $fixtures = "$Bin/../../tests/fixtures/values.tsv";
my $file     = read_results($path);
my @lines    = @{ $file->{lines} };

ok( defined $file->{end}, 'the file has an END line' );
is( scalar @lines, $file->{end}, 'the R count equals END' );

my %seen = map { $_->{name} => 1 } @lines;
for my $name ( FUNCTIONS() ) {
    ok( $seen{$name}, "function $name has a line" );
}

my ( @diffs, $same );
$same = 0;
for my $row (@lines) {
    my $got = replay_line( $row, $fixtures );
    if (   $got->{status} == $row->{status}
        && $got->{result} eq $row->{result}
        && $got->{detail} eq $row->{detail} )
    {
        $same++;
    }
    else {
        push @diffs, "$row->{name}:$row->{case} status $got->{status}/$row->{status}";
    }
}
my $total = scalar @lines;
my $bad   = scalar @diffs;
note "replayed lines: $total, equal: $same, different: $bad";
note $_ for grep { defined } @diffs[ 0 .. ( $#diffs < 9 ? $#diffs : 9 ) ];
is( $bad, 0, 'every R line has the same status, bits and detail' );

done_testing;

1;
