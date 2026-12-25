package main;

use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);

use Test2::V0;
use Math::RiceMath::SpectralEst qw(
    cosine_window periodogram welch cross_spectrum coherence transfer_h1 transfer_h2
    welch_new welch_push welch_finish
);

# Given the cross.tsv reference rows, when each function runs, then it agrees within the Rust tolerance.
sub list {
    my ($text) = @_;
    return [ map { $_ + 0 } grep {length} split /,/x, $text ];
}

sub zeros { my ($n) = @_; return [ (0) x $n ] }

sub zero_complex {
    my ($n) = @_;
    return [ map { { re => 0, im => 0 } } 1 .. $n ];
}

open my $fh, '<', "$Bin/../../tests/fixtures/cross.tsv" or croak "cannot open cross.tsv: $!";
my @rows = map { [ split /\t/x ] } grep { !/^(?:[#]|function)/x } <$fh>;
close $fh or croak 'cannot close cross.tsv';

sub setup {
    my ($row)  = @_;
    my @a      = split /;/x, $row->[1];
    my $n      = $a[1] + 0;
    my $window = zeros($n);
    cosine_window( $a[3] eq 'hann' ? 1 : 0, 1, $window );
    my $options = {
        overlap => $a[2] + 0,
        detrend => $a[4] eq 'none'    ? 0 : 1,
        scaling => $a[5] eq 'density' ? 0 : 1
    };
    return ( $n, $window, $options, $a[0] + 0, list( $a[6] ), list( $a[7] ) );
}

my %seen;
for my $row (@rows) {
    my ( $name, $value, $scale ) = ( $row->[0], $row->[3], $row->[4] + 0 );
    my ( $n, $window, $options, $rate, $x, $y ) = setup($row);
    my $bins  = int( $n / 2 ) + 1;
    my $limit = 1e-10 * $scale;
    $seen{$name}++;
    if ( $name eq 'coherence' ) {
        my $out      = zeros($bins);
        my $segments = coherence( $x, $y, $rate, $window, $options, $out, zeros( 2 * $n ) );
        ok( $segments >= 2, 'coherence segments' );
        my $want = list($value);
        for my $k ( 0 .. $bins - 1 ) {
            next if $want->[$k] == 0;
            ok( abs( $out->[$k] - $want->[$k] ) <= 1e-10, "coherence bin $k" );
        }
        next;
    }
    my %call = (
        cross => \&cross_spectrum,
        h1    => \&transfer_h1,
        h2    => \&transfer_h2,
    );
    my $out = zero_complex($bins);
    $call{$name}->( $x, $y, $rate, $window, $options, $out, zeros( 2 * $n ) );
    my ( $re, $im ) = map { list($_) } split /[|]/x, $value;
    for my $k ( 0 .. $bins - 1 ) {
        next if $name ne 'cross' && $re->[$k] == 0 && $im->[$k] == 0;
        ok( abs( $out->[$k]{re} - $re->[$k] ) <= $limit, "$name re $k" );
        ok( abs( $out->[$k]{im} - $im->[$k] ) <= $limit, "$name im $k" );
    }
}
is( [ sort keys %seen ], [qw(coherence cross h1 h2)], 'every fixture function ran' );

# Given a record of one window, when the periodogram runs, then it is the Welch power with one segment.
{
    my $window = zeros(8);
    cosine_window( 1, 1, $window );
    my $x = [ map { sin( 0.7 * $_ ) + 0.1 * $_ } 0 .. 7 ];
    my ( $p, $w ) = ( zeros(5), zeros(5) );
    periodogram( $x, 1, $window, 1, 0, $p, zeros(24) );
    welch( $x, 1, $window, { overlap => 0, detrend => 1, scaling => 0 }, $w, zeros(40) );
    ok( abs( $p->[$_] - $w->[$_] ) <= 1e-12, "periodogram bin $_" ) for 0 .. 4;
}

# Given blocks of samples, when the stream is pushed and finished, then the power is the Welch power.
{
    my $window  = zeros(8);
    my $options = { overlap => 4, detrend => 1, scaling => 0 };
    cosine_window( 1, 1, $window );
    my @x    = map { sin( 0.7 * $_ ) + 0.1 * $_ } 0 .. 23;
    my $want = zeros(5);
    welch( \@x, 1, $window, $options, $want, zeros(40) );
    my @blocks = ( [ @x[ 0 .. 4 ] ], [ @x[ 5 .. 16 ] ], [ @x[ 17 .. 23 ] ] );
    my ( @all, $power, $segments );
    $power = zeros(5);
    welch_new( 1, $options, $window, [], [], [0], $power, zeros(64) );

    for my $block (@blocks) {
        my $used = scalar @all;
        push @all, @{$block};
        welch_push( 1, $options, $window, $block, [@all], [$used], $power, zeros(64) );
    }
    $segments
        = welch_finish( 1, $options, $window, [], [@all], [ scalar @all ], $power, zeros(64) );
    ok( $segments > 0,                                                        'stream segments' );
    ok( abs( $power->[$_] - $want->[$_] ) <= 1e-12 * ( 1 + abs $want->[$_] ), "stream bin $_" )
        for 0 .. 4;
}

# Given an invalid input, when a new function is called, then it throws the error object.
{
    my $window = zeros(8);
    cosine_window( 1, 1, $window );
    my $options = { overlap => 0, detrend => 1, scaling => 0 };
    ok( dies { coherence( [ (0) x 16 ], [ (0) x 16 ], -1, $window, $options, zeros(5), zeros(16) ) }
        ,
        'coherence with a negative rate dies'
    );
    ok( dies { periodogram( [ (0) x 8 ], 1, $window, 1, 0, zeros(2), zeros(24) ) },
        'periodogram with a short output dies' );
    ok( dies { welch_finish( 1, $options, $window, [], [], [0], zeros(5), zeros(64) ) },
        'welch_finish with no segment dies' );
}

done_testing;

1;
