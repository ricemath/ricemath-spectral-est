package Math::RiceMath::SpectralEst;

use strict;
use warnings;

use Exporter 'import';
use Math::RiceMath::SpectralEst::Error;
use Math::RiceMath::SpectralEst::FFI;

our $VERSION   = '0.0.0';
our @EXPORT_OK = ();

# One line for each public function: name, then the tokens of the C request struct in
# field order. A token is "name:kind"; see Math::RiceMath::SpectralEst::FFI.
my @TABLE = (
    [ kaiser              => 'beta:F out:bF' ],
    [ coherent_gain       => 'window:vF result:rF' ],
    [ noise_bandwidth     => 'window:vF result:rF' ],
    [ dpss                => 'half_bandwidth:F count:S out:bF ratios:bF work:bD' ],
    [ multitaper          => 'x:vF rate:F tapers:K power:bF scratch:bD' ],
    [ multitaper_adaptive => 'x:vF rate:F tapers:K power:bF scratch:bD' ],
    [ multitaper_f_test   => 'x:vF rate:F tapers:K f:bF scratch:bD' ],
    [   multitaper_u =>
            'x:vF std_dev:vF rate:F tapers:K weighting:U power:bF uncertainty:X scratch:bD'
    ],
    [ tone_frequency   => 'x:vC work:bC result:rF' ],
    [ tone_frequency_u => 'x:vC std_dev:vC work:bC result:rT' ],
    [ naff             => 'x:vC count:S out:bF work:bC' ],
    [ polar            => 'value:Z variance:V result:rP' ],
);

sub _install {
    my ( $name, $cname, $tokens, $prec ) = @_;
    my $impl;
    my $code = sub {
        $impl ||= Math::RiceMath::SpectralEst::FFI::make_function( $name, $cname,
            [ split ' ', $tokens ], $prec );
        return $impl->(@_);
    };
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- install subs from the table
    no strict 'refs';
    *{ __PACKAGE__ . "::$name" } = $code;
    return;
}

for my $line (@TABLE) {
    my ( $name, $tokens ) = @{$line};
    _install( $name,         "rm_spectralest_$name",       $tokens, 'f64' );
    _install( "${name}_f32", "rm_spectralest_${name}_f32", $tokens, 'f32' );
    push @EXPORT_OK, $name, "${name}_f32";
}

1;

__END__

=head1 NAME

Math::RiceMath::SpectralEst - spectral estimation over the ricemath C library

=head1 SYNOPSIS

    use Math::RiceMath::SpectralEst qw(kaiser coherent_gain);

    my @window = (0) x 8;
    kaiser( 5.0, \@window );
    my $gain = coherent_gain( \@window );

=head1 DESCRIPTION

This module binds the C library of the ricemath spectral estimation crate with
L<FFI::Platypus>. The library is found with C<RICEMATH_SPECTRAL_EST_LIB> or under
C<target/release> in the repository.

Each function has an C<_f32> twin for single precision. An input array is an array
reference of numbers. A complex number is a hash reference with C<re> and C<im>.
An output array reference gives its length and is filled in place on success. A
function with a scalar result returns it. A function with no result returns 1.
Each function gets its arguments in the order of its description.

=head1 FUNCTIONS

=head2 kaiser

C<kaiser($beta, \@out)> fills C<@out> with a Kaiser window.

=head2 coherent_gain

C<coherent_gain(\@window)> returns the mean of the window.

=head2 noise_bandwidth

C<noise_bandwidth(\@window)> returns the equivalent noise bandwidth in bins.

=head2 dpss

C<dpss($half_bandwidth, $count, \@out, \@ratios, \@work)> fills the Slepian tapers
and their concentration ratios. C<@work> is double for both precisions.

=head2 multitaper

C<multitaper(\@x, $rate, $tapers, \@power, \@scratch)> fills the equal-weight power
density. C<$tapers> is C<{ half_bandwidth =E<gt> $nw, count =E<gt> $k }>.

=head2 multitaper_adaptive

C<multitaper_adaptive(\@x, $rate, $tapers, \@power, \@scratch)> fills the adaptive power.

=head2 multitaper_f_test

C<multitaper_f_test(\@x, $rate, $tapers, \@f, \@scratch)> fills the line F statistic.

=head2 multitaper_u

C<multitaper_u(\@x, \@std_dev, $rate, $tapers, $weighting, \@power, $uncertainty, \@scratch)>
fills the power and C<$uncertainty>, a hash reference of the array references
C<std_dev>, C<bias> and C<degrees_of_freedom>. C<$weighting> is 0 (equal) or 1 (adaptive).

=head2 tone_frequency

C<tone_frequency(\@x, \@work)> returns the frequency in cycles per sample.
C<@x> and C<@work> hold complex numbers.

=head2 tone_frequency_u

C<tone_frequency_u(\@x, \@std_dev, \@work)> returns C<{ frequency, std_dev }>.

=head2 naff

C<naff(\@x, $count, \@out, \@work)> fills the strongest frequencies in C<@out>.

=head2 polar

C<polar($value, $variance)> returns C<{ amplitude, amplitude_std_dev, phase,
phase_std_dev }>. C<$variance> has C<re>, C<im> and C<covariance>.

=head2 kaiser_f32

Single precision C<kaiser>.

=head2 coherent_gain_f32

Single precision C<coherent_gain>.

=head2 noise_bandwidth_f32

Single precision C<noise_bandwidth>.

=head2 dpss_f32

Single precision C<dpss>.

=head2 multitaper_f32

Single precision C<multitaper>.

=head2 multitaper_adaptive_f32

Single precision C<multitaper_adaptive>.

=head2 multitaper_f_test_f32

Single precision C<multitaper_f_test>.

=head2 multitaper_u_f32

Single precision C<multitaper_u>.

=head2 tone_frequency_f32

Single precision C<tone_frequency>.

=head2 tone_frequency_u_f32

Single precision C<tone_frequency_u>.

=head2 naff_f32

Single precision C<naff>.

=head2 polar_f32

Single precision C<polar>.

=head1 ERRORS

A non-zero C status throws an object of a class under
L<Math::RiceMath::SpectralEst::Error>: C<InvalidInput>, C<Length>, C<Overflow>,
C<NullPointer> or C<Internal>. The object has C<status>, C<kind>, C<kind_name>,
C<field> and C<reason> from the C detail. A missing library throws C<LibraryNotFound>.
A call with the wrong number of arguments croaks.

=head1 LICENSE

MIT OR Apache-2.0

=cut
