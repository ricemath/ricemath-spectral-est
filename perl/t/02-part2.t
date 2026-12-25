package main;

use strict;
use warnings;
use Carp qw(croak);

use Test2::V0;
use Math::RiceMath::SpectralEst;

my $pkg = 'Math::RiceMath::SpectralEst';

# Bits of a double or of a float.
sub dbits { my ($v) = @_; return unpack 'Q', pack 'd', $v }
sub fbits { my ($v) = @_; return unpack 'L', pack 'f', $v }

my %CLASS_OF = (
    1 => 'InvalidInput',
    2 => 'Length',
    3 => 'Overflow',
    4 => 'NullPointer',
    5 => 'Internal',
);

sub thrown {
    my ($code) = @_;
    my $ok = eval { $code->(); 1 };
    return $ok ? undef : $@;
}

sub check_error {
    my ( $error, $label ) = @_;
    ok( ref $error && $error->isa('Math::RiceMath::SpectralEst::Error'), "$label: error object" );
    my $class = 'Math::RiceMath::SpectralEst::Error::' . $CLASS_OF{ $error->status };
    isa_ok( $error, [$class], "$label: class of the C status" );
    is( $error->kind, $error->status, "$label: kind is the C kind" );
    like( $error->field,  qr/\S/x, "$label: field from the C detail" );
    like( $error->reason, qr/\S/x, "$label: reason from the C detail" );
    like( "$error",       qr/\S/x, "$label: stringifies" );
    return;
}

subtest 'export list' => sub {
    is( scalar @Math::RiceMath::SpectralEst::EXPORT_OK,
        104,
        'parts 2 and 3, light curves, cross spectra and the stream: 52 functions and 52 twins' );
    for my $name (@Math::RiceMath::SpectralEst::EXPORT_OK) {
        ok( $pkg->can($name), "$name is defined" );
    }
};

# Exact results: the mean and the noise bandwidth of a constant window are exact.
subtest 'taper: constant window' => sub {
    my @w = (2) x 4;
    is( dbits( Math::RiceMath::SpectralEst::coherent_gain( \@w ) ), dbits(2), 'coherent_gain f64' );
    is( dbits( Math::RiceMath::SpectralEst::noise_bandwidth( \@w ) ),
        dbits(1), 'noise_bandwidth f64' );
    is( fbits( Math::RiceMath::SpectralEst::coherent_gain_f32( \@w ) ),
        fbits(2), 'coherent_gain f32' );
    is( fbits( Math::RiceMath::SpectralEst::noise_bandwidth_f32( \@w ) ),
        fbits(1), 'noise_bandwidth f32' );
    my @out = (0) x 5;
    Math::RiceMath::SpectralEst::kaiser( 0, \@out );
    is( [ map { dbits($_) } @out ], [ ( dbits(1) ) x 5 ], 'kaiser with beta 0 is rectangular' );
};

subtest 'taper: dpss' => sub {
    my @out    = (0) x 16;
    my @ratios = (0) x 2;
    my @work   = (0) x 24;
    Math::RiceMath::SpectralEst::dpss( 2, 2, \@out, \@ratios, \@work );
    my $energy = 0;
    $energy += $_ * $_ for @out[ 0 .. 7 ];
    ok( abs( $energy - 1 ) < 1e-12,             'first taper has unit energy' );
    ok( $ratios[0] > 0.99 && $ratios[0] <= 1.0, 'first concentration ratio near 1' );
};

subtest 'multitaper' => sub {
    my @x       = map { ( ( $_ * 7 ) % 5 ) - 2 + 0.5 * $_ / 16 } 0 .. 15;
    my $tapers  = { half_bandwidth => 2, count => 3 };
    my @scratch = (0) x 400;
    for my $name (qw(multitaper multitaper_adaptive multitaper_f_test)) {
        my @power = (0) x 9;
        $pkg->can($name)->( \@x, 1, $tapers, \@power, \@scratch );
        is( scalar @power, 9, "$name keeps its length" );
        ok( ( !grep { $_ < 0 } @power ) && ( grep { $_ > 0 } @power ),
            "$name fills non-negative values" );
    }
    my %u     = map { $_ => [ (0) x 9 ] } qw(std_dev bias degrees_of_freedom);
    my @power = (0) x 9;
    $pkg->can('multitaper_u')->( \@x, [0.25], 1, $tapers, 0, \@power, \%u, \@scratch );
    ok( ( grep { $_ > 0 } @power ) && ( grep { $_ > 0 } @{ $u{std_dev} } ),
        'multitaper_u fills power and uncertainty' );
};

subtest 'tone' => sub {
    my @x = map {
        {   re => cos( 2 * 3.141592653589793 * 0.125 * $_ ),
            im => sin( 2 * 3.141592653589793 * 0.125 * $_ )
        }
    } 0 .. 7;
    my @work = map { { re => 0, im => 0 } } 0 .. 7;
    my $f    = Math::RiceMath::SpectralEst::tone_frequency( \@x, \@work );
    ok( abs( $f - 0.125 ) < 1e-3, 'tone_frequency finds 0.125 cycles per sample' );
    my $u = Math::RiceMath::SpectralEst::tone_frequency_u( \@x, [ { re => 0.1, im => 0.1 } ],
        \@work );
    is( dbits( $u->{frequency} ),
        dbits($f), 'tone_frequency_u value has the bits of tone_frequency' );
    my @out = (0) x 2;
    Math::RiceMath::SpectralEst::naff( \@x, 2, \@out, \@work );
    ok( abs( $out[0] - 0.125 ) < 1e-3, 'naff finds the tone first' );
};

subtest 'uncertainty: polar' => sub {
    my $p = Math::RiceMath::SpectralEst::polar( { re => 3, im => 4 },
        { re => 0.01, im => 0.04, covariance => 0.005 } );
    is( dbits( $p->{amplitude} ), dbits(5), 'amplitude of 3+4i' );
    ok( $p->{amplitude_std_dev} > 0 && $p->{phase_std_dev} > 0, 'uncertainties are positive' );
    my $q = Math::RiceMath::SpectralEst::polar_f32( { re => 3, im => 4 },
        { re => 0.01, im => 0.04, covariance => 0.005 } );
    is( fbits( $q->{amplitude} ), fbits(5), 'f32 amplitude of 3+4i' );
};

subtest 'errors carry the C detail' => sub {
    my @cases = (
        [ taper => sub { Math::RiceMath::SpectralEst::kaiser( -1, [ (0) x 4 ] ) } ],
        [   multitaper => sub {
                Math::RiceMath::SpectralEst::multitaper(
                    [ (1) x 16 ],
                    1,
                    { half_bandwidth => 2, count => 0 },
                    [ (0) x 9 ],
                    [ (0) x 120 ]
                );
            }
        ],
        [   tone => sub {
                Math::RiceMath::SpectralEst::tone_frequency( [ ( { re => 0, im => 0 } ) x 2 ],
                    [ { re => 0, im => 0 } ] );
            }
        ],
        [   uncertainty => sub {
                Math::RiceMath::SpectralEst::polar( { re => 0, im => 0 },
                    { re => 0.01, im => 0.04, covariance => 0 } );
            }
        ],
    );
    for my $case (@cases) {
        my $error = thrown( $case->[1] );
        check_error( $error, $case->[0] );
    }
};

subtest 'argument count' => sub {
    like(
        thrown( sub { Math::RiceMath::SpectralEst::kaiser(1) } ),
        qr/takes[ ]2[ ]arguments/x,
        'wrong count croaks'
    );
};

subtest 'POD for every export' => sub {
    my $file = $INC{'Math/RiceMath/SpectralEst.pm'};
    open my $fh, '<', $file or croak "cannot read $file: $!";
    my %documented = map { /^=head[12]\s+(\w+)/x ? ( $1 => 1 ) : () } <$fh>;
    close $fh or croak "cannot close $file: $!";
    for my $name (@Math::RiceMath::SpectralEst::EXPORT_OK) {
        ok( $documented{$name}, "POD for $name" );
    }
    ok( $documented{ERRORS}, "ERRORS section" );
};

done_testing;

1;
