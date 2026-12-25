package main;

use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);

use Test2::V0;
use Math::RiceMath::SpectralEst qw(
    excess_variance structure_function interpolated_cross_correlation discrete_correlation
    correlation_interval drw_covariance drw_structure_function drw_power
    drw_from_driving_amplitude drw_from_sf_infinity drw_log_likelihood drw_fit_mean drw_simulate
    bending_power_law broken_power_law
    drw_log_likelihood_f32 excess_variance_f32 drw_covariance_f32
);

# Given the drw.tsv reference rows, when each walk function runs, then it agrees within the Rust tolerance.
sub list {
    my ($text) = @_;
    return [ map { $_ + 0 } grep {length} split /,/x, $text ];
}

sub near {
    my ( $got, $want, $limit, $name ) = @_;
    my $scale = abs $want > 1 ? abs $want : 1;
    ok( abs( $got - $want ) <= $limit * $scale, $name ) or diag "got $got, want $want";
    return;
}

open my $fh, '<', "$Bin/../../tests/fixtures/drw.tsv" or croak "cannot open drw.tsv: $!";
my @rows = map { [ split /\t/x ] } grep { !/^(?:[#]|function)/x } <$fh>;
close $fh or croak 'cannot close drw.tsv';

my %model = (
    covariance         => \&drw_covariance,
    structure_function => \&drw_structure_function,
    power              => \&drw_power,
);

my %replay = (
    log_likelihood => sub {
        my ( $a, $want ) = @_;
        my $out = [0];
        drw_log_likelihood(
            list( $a->[0] ),
            list( $a->[1] ),
            list( $a->[2] ),
            @{$a}[ 3 .. 5 ],
            $out
        );
        near( $out->[0], $want->[0], 1e-11, 'log likelihood' );
        my $single = [0];
        drw_log_likelihood_f32(
            list( $a->[0] ),
            list( $a->[1] ),
            list( $a->[2] ),
            @{$a}[ 3 .. 5 ],
            $single
        );
        near( $single->[0], $want->[0], 1e-3, 'log likelihood f32' );
    },
    fit_mean => sub {
        my ( $a, $want ) = @_;
        my $three = [ 0, 0, 0 ];
        drw_fit_mean( list( $a->[0] ), list( $a->[1] ), list( $a->[2] ), $a->[3], $a->[4], $three );
        near( $three->[$_], $want->[$_], 1e-10, "fit mean $_" ) for 0 .. 2;
    },
    simulate => sub {
        my ( $a, $want ) = @_;
        my $t   = list( $a->[0] );
        my $sim = [ (0) x scalar @{$t} ];
        drw_simulate( $t, list( $a->[1] ), @{$a}[ 2 .. 5 ], $sim );
        near( $sim->[$_], $want->[$_], 1e-12, "simulate $_" ) for 0 .. $#{$want};
    },
);

my $seen = 0;
for my $row (@rows) {
    my ( $fn, $args, undef, $value ) = @{$row};
    my @a    = split /;/x, $args;
    my $want = list($value);
    if ( $model{$fn} ) {
        my $out = [0];
        $model{$fn}->( @a[ 0 .. 2 ], $out );
        near( $out->[0], $want->[0], 1e-14, "drw $fn" );
    }
    elsif ( $replay{$fn} ) {
        $replay{$fn}->( \@a, $want );
    }
    else {next}
    $seen++;
}
ok( $seen >= 40, "replayed $seen drw rows" );

# Given identities of light curves, when each function runs, then it gives the known value.
my @t  = map { $_ + 0.01 * sin $_ } 0 .. 15;
my @y  = map { 2 + sin 0.7 * $_ } 0 .. 15;
my @sd = (0.1) x 16;
my $ev = [ (0) x 8 ];
excess_variance( \@y, \@sd, $ev );
near( $ev->[2], 0.01,                1e-12, 'noise variance is the mean of the squared errors' );
near( $ev->[3], $ev->[1] - $ev->[2], 1e-12, 'excess variance is variance minus noise variance' );
my $evf = [ (0) x 8 ];
excess_variance_f32( \@y, \@sd, $evf );
near( $evf->[1], $ev->[1], 1e-4, 'excess variance in float' );

my ( $sq, $pairs, $work ) = ( [ 0, 0, 0 ], [ 0, 0, 0 ], [ (0) x 9 ] );
structure_function( \@t, \@y, \@sd, [ 0, 2, 4, 6 ], 0, $sq, $pairs, $work );
ok( !( grep { $_ <= 0 } @{$pairs} ), 'every structure function bin has pairs' );

my ( $cc, $cp ) = ( [ 0, 0 ], [ 0, 0 ] );
interpolated_cross_correlation( \@t, \@y, \@t, \@y, [ 0, 0.5 ], 2, 3, $cc, $cp );
near( $cc->[0], 1, 1e-12, 'self correlation at lag 0 is 1' );

my ( $dc, $de, $dp, $dw ) = ( [ 0, 0 ], [ 0, 0 ], [ 0, 0 ], [ (0) x 4 ] );
discrete_correlation( \@t, \@y, \@sd, \@t, \@y, \@sd, [ -0.5, 0.5, 2.5 ], $dc, $de, $dp, $dw );
ok( $dc->[0] > 0.9, 'discrete self correlation is high' );

my $ci = [ 0, 0 ];
correlation_interval( 0.5, 10, $ci );
ok( $ci->[0] > 0 && $ci->[1] > 0, 'correlation interval errors are positive' );

my $w = [ 0, 0 ];
drw_from_driving_amplitude( 3, 2, $w );
near( $w->[0], 3, 1e-12, 'walk std dev = sigma hat * sqrt(tau / 2)' );
drw_from_sf_infinity( 3, 2, $w );
ok( $w->[0] > 0, 'walk from the structure function at infinity' );

my $one = [0];
bending_power_law( 1, 3, 1, 1, 2, $one );
ok( $one->[0] > 0, 'bending power law' );
broken_power_law( 1, 3, 1, 1, 2, $one );
ok( $one->[0] > 0, 'broken power law' );

my ( $s1, $s2 ) = ( [ (0) x 16 ], [ (0) x 16 ] );
drw_simulate( \@t, \@sd, 0.5, 1, 2, 7, $s1 );
drw_simulate( \@t, \@sd, 0.5, 1, 2, 7, $s2 );
is( $s1, $s2, 'the same seed gives the same values' );

# Given an invalid input, when each function runs, then it throws an error object.
my $error = dies { excess_variance( [1], [0.1], [ (0) x 8 ] ) };
ok( ref $error,                                         'one sample is an error object' );
ok( dies { correlation_interval( 1.5, 10, [ 0, 0 ] ) }, 'r above 1 is an error' );
ok( dies { drw_covariance_f32( 1, -1, 2, [0] ) },       'a negative std dev is an error' );

done_testing;

1;
