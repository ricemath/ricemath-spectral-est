package Math::RiceMath::SpectralEst;

use strict;
use warnings;

use Exporter 'import';
use Math::RiceMath::SpectralEst::Error;
use Math::RiceMath::SpectralEst::FFI;

our $VERSION   = '0.1.0';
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
    [ stft             => 'x:vF window:vF hop:S out:bC scratch:bC result:rS' ],
    [ istft            => 'x:vC window:vF hop:S out:bF scratch:bC result:rS' ],
    [ analytic_signal  => 'x:vF out:bC scratch:bC' ],
    [ stft_u => 'x:vF std_dev:vF window:vF hop:S out:bC variance:bV scratch:bC result:rS' ],
    [ analytic_signal_u => 'x:vF std_dev:vF out:bC variance:bV scratch:bC' ],
    [ lomb_scargle      => 't:vF y:vF std_dev:vF frequencies:vF options:L power:bF' ],
    [ fast_scratch_len  => 'count:S options:L result:rS' ],
    [ lomb_scargle_fast => 't:vF y:vF std_dev:vF frequencies:vF options:L power:bF scratch:bD' ],
    [ lomb_scargle_u    => 't:vF y:vF std_dev:vF frequencies:vF options:L power:bF uncertainty:Y' ],
    [ false_alarm_probability => 'power:F samples:S options:L result:rF' ],
    [ welch                   => 'x:vF rate:F window:vF options:W power:bF scratch:bF' ],
    [ welch_u => 'x:vF std_dev:vF rate:F window:vF options:W power:bF uncertainty:X scratch:bF' ],
    [ cosine_window => 'window:U symmetry:U out:bF' ],

    # Cross spectrum, coherence, transfer functions and the Welch stream.
    [ periodogram => 'x:vF rate:F window:vF detrend:U scaling:U out:bF scratch:bF' ],
    [ cross_spectrum => 'x:vF y:vF rate:F window:vF options:W out:bC scratch:bF result:rS' ],
    [ coherence      => 'x:vF y:vF rate:F window:vF options:W out:bF scratch:bF result:rS' ],
    [ cross_spectrum_scratch_len => 'n:S result:rS' ],
    [ transfer_h1    => 'x:vF y:vF rate:F window:vF options:W out:bC scratch:bF result:rS' ],
    [ transfer_h2    => 'x:vF y:vF rate:F window:vF options:W out:bC scratch:bF result:rS' ],
    [   welch_new =>
            'rate:F options:W window:vF x:vF archive:bF used:bS result:rS power:bF scratch:bF'
    ],
    [   welch_push =>
            'rate:F options:W window:vF x:vF archive:bF used:bS result:rS power:bF scratch:bF'
    ],
    [   welch_finish =>
            'rate:F options:W window:vF x:vF archive:bF used:bS result:rS power:bF scratch:bF'
    ],

    # Light curves and the damped random walk. A size_t buffer also holds a uint64_t count.
    [ excess_variance => 'y:vF std_dev:vF out:bF' ],
    [   structure_function =>
            't:vF y:vF std_dev:vF lag_edges:vF estimator:U squared:bF pairs:bS work:bD'
    ],
    [   interpolated_cross_correlation =>
            't_a:vF a:vF t_b:vF b:vF lags:vF mode:U min_pairs:S correlation:bF pairs:bS'
    ],
    [   discrete_correlation =>
            't_a:vF a:vF std_dev_a:vF t_b:vF b:vF std_dev_b:vF lag_edges:vF correlation:bF std_err:bF pairs:bS work:bD'
    ],
    [ correlation_interval     => 'r:F pairs:S out:bF' ],
    [ drw_covariance           => 'x:F std_dev:F tau:F out:bF' ],
    [ drw_structure_function   => 'x:F std_dev:F tau:F out:bF' ],
    [ drw_power                => 'x:F std_dev:F tau:F out:bF' ],
    [ drw_covariance_u         => 'x:F std_dev:F tau:F std_dev_u:F tau_u:F out:bF' ],
    [ drw_structure_function_u => 'x:F std_dev:F tau:F std_dev_u:F tau_u:F out:bF' ],
    [ drw_power_u              => 'x:F std_dev:F tau:F std_dev_u:F tau_u:F out:bF' ],
    [   bending_power_law =>
            'frequency:F amplitude:F knee_frequency:F slope_low:F slope_high:F out:bF'
    ],
    [   broken_power_law =>
            'frequency:F amplitude:F knee_frequency:F slope_low:F slope_high:F out:bF'
    ],
    [ drw_from_driving_amplitude => 'amplitude:F tau:F out:bF' ],
    [ drw_from_sf_infinity       => 'amplitude:F tau:F out:bF' ],
    [ drw_log_likelihood         => 't:vF y:vF std_dev:vF mean:F walk_std_dev:F tau:F out:bF' ],
    [ drw_fit_mean               => 't:vF y:vF std_dev:vF walk_std_dev:F tau:F out:bF' ],
    [ drw_simulate               => 't:vF std_dev:vF mean:F walk_std_dev:F tau:F seed:N out:bF' ],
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

=head2 stft

C<stft(\@x, \@window, $hop, \@out, \@scratch)> fills C<@out> with the complex frames
and returns the frame count. C<@out> and C<@scratch> hold complex numbers.

=head2 istft

C<istft(\@frames, \@window, $hop, \@out, \@scratch)> fills C<@out> with real samples
and returns the covered sample count.

=head2 analytic_signal

C<analytic_signal(\@x, \@out, \@scratch)> fills C<@out> with the complex analytic signal.

=head2 stft_u

C<stft_u(\@x, \@std_dev, \@window, $hop, \@out, \@variance, \@scratch)> is C<stft>
with the complex variance of each bin in C<@variance>, as hash references with
C<re>, C<im> and C<covariance>.

=head2 analytic_signal_u

C<analytic_signal_u(\@x, \@std_dev, \@out, \@variance, \@scratch)> is C<analytic_signal>
with the complex variance of each sample.

=head2 lomb_scargle

C<lomb_scargle(\@t, \@y, \@std_dev, \@frequencies, $options, \@power)> fills the
normalized power. C<$options> is C<{ terms =E<gt> $n, fit_mean =E<gt> 0 or 1 }>.

=head2 fast_scratch_len

C<fast_scratch_len($count, $options)> returns the number of doubles that
C<lomb_scargle_fast> needs as scratch.

=head2 lomb_scargle_fast

C<lomb_scargle_fast(\@t, \@y, \@std_dev, \@frequencies, $options, \@power, \@scratch)>
is the fast approximation. C<@scratch> is double for both precisions.

=head2 lomb_scargle_u

C<lomb_scargle_u(\@t, \@y, \@std_dev, \@frequencies, $options, \@power, $uncertainty)>
fills the power and C<$uncertainty>, a hash reference of the array references
C<std_dev> and C<bias>.

=head2 false_alarm_probability

C<false_alarm_probability($power, $samples, $options)> returns the probability.

=head2 welch

C<welch(\@x, $rate, \@window, $options, \@power, \@scratch)> fills the one-sided power.
C<$options> is C<{ overlap =E<gt> $n, detrend =E<gt> 0 or 1, scaling =E<gt> 0 or 1 }>:
detrend 0 keeps the samples and 1 subtracts the mean; scaling 0 is density and 1 is spectrum.

=head2 welch_u

C<welch_u(\@x, \@std_dev, $rate, \@window, $options, \@power, $uncertainty, \@scratch)>
fills the power and C<$uncertainty>, a hash reference of the array references
C<std_dev>, C<bias> and C<degrees_of_freedom>.

=head2 cosine_window

C<cosine_window($window, $symmetry, \@out)> fills C<@out> with a cosine-sum window.
C<$window> is the index of the window kind and C<$symmetry> is 0 (symmetric) or 1 (periodic).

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

=head2 stft_f32

Single precision C<stft>.

=head2 istft_f32

Single precision C<istft>.

=head2 analytic_signal_f32

Single precision C<analytic_signal>.

=head2 stft_u_f32

Single precision C<stft_u>.

=head2 analytic_signal_u_f32

Single precision C<analytic_signal_u>.

=head2 lomb_scargle_f32

Single precision C<lomb_scargle>.

=head2 fast_scratch_len_f32

Single precision C<fast_scratch_len>.

=head2 lomb_scargle_fast_f32

Single precision C<lomb_scargle_fast>.

=head2 lomb_scargle_u_f32

Single precision C<lomb_scargle_u>.

=head2 false_alarm_probability_f32

Single precision C<false_alarm_probability>.

=head2 welch_f32

Single precision C<welch>.

=head2 welch_u_f32

Single precision C<welch_u>.

=head2 cosine_window_f32

Single precision C<cosine_window>.

=head2 periodogram

C<periodogram(\@x, $rate, \@window, $detrend, $scaling, \@out, \@scratch)> fills C<@out> with the power of one record. C<@x> has the length of the window.
A bad input throws an error object and leaves the outputs unchanged.

=head2 periodogram_f32

Single precision C<periodogram>.

=head2 cross_spectrum

C<cross_spectrum(\@x, \@y, $rate, \@window, $options, \@out, \@scratch)> fills C<@out> with the complex cross spectrum, the mean of conj(X) * Y, and returns the segment count. C<$options> is as for C<welch>.
A bad input throws an error object and leaves the outputs unchanged.

=head2 cross_spectrum_f32

Single precision C<cross_spectrum>.

=head2 coherence

C<coherence(\@x, \@y, $rate, \@window, $options, \@out, \@scratch)> fills C<@out> with the magnitude-squared coherence, from 0 to 1 for each bin, and returns the segment count.
A bad input throws an error object and leaves the outputs unchanged.

=head2 coherence_f32

Single precision C<coherence>.

=head2 transfer_h1

C<transfer_h1(\@x, \@y, $rate, \@window, $options, \@out, \@scratch)> fills C<@out> with the complex H1 transfer function and returns the segment count.
A bad input throws an error object and leaves the outputs unchanged.

=head2 transfer_h1_f32

Single precision C<transfer_h1>.

=head2 transfer_h2

C<transfer_h2(\@x, \@y, $rate, \@window, $options, \@out, \@scratch)> fills C<@out> with the complex H2 transfer function and returns the segment count.
A bad input throws an error object and leaves the outputs unchanged.

=head2 transfer_h2_f32

Single precision C<transfer_h2>.

=head2 cross_spectrum_scratch_len

C<cross_spectrum_scratch_len($n)> returns the number of numbers that the cross spectrum functions need as scratch for a window of C<$n> samples.
A bad input throws an error object.

=head2 cross_spectrum_scratch_len_f32

Single precision C<cross_spectrum_scratch_len>.

=head2 welch_new

C<welch_new($rate, $options, \@window, \@x, \@archive, \@used, \@power, \@scratch)> starts a Welch stream. Use the same settings and buffers for all calls of one stream. C<@x> is empty. C<@used> has one number. C<@archive> holds all samples so far; its length is the stream capacity. The scratch has 8 times the window length.
A bad input throws an error object and leaves the outputs unchanged.

=head2 welch_new_f32

Single precision C<welch_new>.

=head2 welch_push

C<welch_push($rate, $options, \@window, \@x, \@archive, \@used, \@power, \@scratch)> adds the block C<@x> to the stream. C<@archive> holds the samples before the block and then the block; C<@used> has the number of samples before the block. C<@power> gets the sums that are not yet normalized.
A bad input throws an error object and leaves the outputs unchanged.

=head2 welch_push_f32

Single precision C<welch_push>.

=head2 welch_finish

C<welch_finish($rate, $options, \@window, \@x, \@archive, \@used, \@power, \@scratch)> ends the stream. C<@x> is empty. C<@power> gets the mean power. It returns the segment count.
A bad input throws an error object and leaves the outputs unchanged.

=head2 welch_finish_f32

Single precision C<welch_finish>.

=head2 excess_variance

C<excess_variance(\@y, \@std_dev, \@out)> fills C<out> with the excess variance of a light curve, the variance beyond the measurement noise.
A bad input throws an error object and leaves the outputs unchanged.

=head2 excess_variance_f32

Single precision C<excess_variance>.

=head2 structure_function

C<structure_function(\@t, \@y, \@std_dev, \@lag_edges, $estimator, \@squared, \@pairs, \@work)> fills C<squared>, C<pairs> with the noise-corrected structure function in lag bins, with the pair count of each bin.
A bad input throws an error object and leaves the outputs unchanged.

=head2 structure_function_f32

Single precision C<structure_function>.

=head2 interpolated_cross_correlation

C<interpolated_cross_correlation(\@t_a, \@a, \@t_b, \@b, \@lags, $mode, $min_pairs, \@correlation, \@pairs)> fills C<correlation>, C<pairs> with the cross-correlation of two light curves at given lags, by linear interpolation.
A bad input throws an error object and leaves the outputs unchanged.

=head2 interpolated_cross_correlation_f32

Single precision C<interpolated_cross_correlation>.

=head2 discrete_correlation

C<discrete_correlation(\@t_a, \@a, \@std_dev_a, \@t_b, \@b, \@std_dev_b, \@lag_edges, \@correlation, \@std_err, \@pairs, \@work)> fills C<correlation>, C<std_err>, C<pairs> with the discrete correlation function of two light curves, with its error.
A bad input throws an error object and leaves the outputs unchanged.

=head2 discrete_correlation_f32

Single precision C<discrete_correlation>.

=head2 correlation_interval

C<correlation_interval($r, $pairs, \@out)> fills C<out> with a confidence interval of a correlation coefficient from the pair count.
A bad input throws an error object and leaves the outputs unchanged.

=head2 correlation_interval_f32

Single precision C<correlation_interval>.

=head2 drw_covariance

C<drw_covariance($x, $std_dev, $tau, \@out)> fills C<out> with the damped random walk covariance.
A bad input throws an error object and leaves the outputs unchanged.

=head2 drw_covariance_f32

Single precision C<drw_covariance>.

=head2 drw_structure_function

C<drw_structure_function($x, $std_dev, $tau, \@out)> fills C<out> with the damped random walk structure function.
A bad input throws an error object and leaves the outputs unchanged.

=head2 drw_structure_function_f32

Single precision C<drw_structure_function>.

=head2 drw_power

C<drw_power($x, $std_dev, $tau, \@out)> fills C<out> with the damped random walk power spectrum.
A bad input throws an error object and leaves the outputs unchanged.

=head2 drw_power_f32

Single precision C<drw_power>.

=head2 drw_covariance_u

C<drw_covariance_u($x, $std_dev, $tau, $std_dev_u, $tau_u, \@out)> fills C<out> with the damped random walk covariance, with the uncertainty of the parameters.
A bad input throws an error object and leaves the outputs unchanged.

=head2 drw_covariance_u_f32

Single precision C<drw_covariance_u>.

=head2 drw_structure_function_u

C<drw_structure_function_u($x, $std_dev, $tau, $std_dev_u, $tau_u, \@out)> fills C<out> with the damped random walk structure function, with the uncertainty of the parameters.
A bad input throws an error object and leaves the outputs unchanged.

=head2 drw_structure_function_u_f32

Single precision C<drw_structure_function_u>.

=head2 drw_power_u

C<drw_power_u($x, $std_dev, $tau, $std_dev_u, $tau_u, \@out)> fills C<out> with the damped random walk power, with the uncertainty of the parameters.
A bad input throws an error object and leaves the outputs unchanged.

=head2 drw_power_u_f32

Single precision C<drw_power_u>.

=head2 bending_power_law

C<bending_power_law($frequency, $amplitude, $knee_frequency, $slope_low, $slope_high, \@out)> fills C<out> with a bending power law spectrum.
A bad input throws an error object and leaves the outputs unchanged.

=head2 bending_power_law_f32

Single precision C<bending_power_law>.

=head2 broken_power_law

C<broken_power_law($frequency, $amplitude, $knee_frequency, $slope_low, $slope_high, \@out)> fills C<out> with a broken power law spectrum.
A bad input throws an error object and leaves the outputs unchanged.

=head2 broken_power_law_f32

Single precision C<broken_power_law>.

=head2 drw_from_driving_amplitude

C<drw_from_driving_amplitude($amplitude, $tau, \@out)> fills C<out> with the damped random walk standard deviation and variance from the driving amplitude.
A bad input throws an error object and leaves the outputs unchanged.

=head2 drw_from_driving_amplitude_f32

Single precision C<drw_from_driving_amplitude>.

=head2 drw_from_sf_infinity

C<drw_from_sf_infinity($amplitude, $tau, \@out)> fills C<out> with the damped random walk parameters from the structure function at infinity.
A bad input throws an error object and leaves the outputs unchanged.

=head2 drw_from_sf_infinity_f32

Single precision C<drw_from_sf_infinity>.

=head2 drw_log_likelihood

C<drw_log_likelihood(\@t, \@y, \@std_dev, $mean, $walk_std_dev, $tau, \@out)> fills C<out> with the damped random walk log likelihood of a light curve.
A bad input throws an error object and leaves the outputs unchanged.

=head2 drw_log_likelihood_f32

Single precision C<drw_log_likelihood>.

=head2 drw_fit_mean

C<drw_fit_mean(\@t, \@y, \@std_dev, $walk_std_dev, $tau, \@out)> fills C<out> with the best mean and its uncertainty for a damped random walk.
A bad input throws an error object and leaves the outputs unchanged.

=head2 drw_fit_mean_f32

Single precision C<drw_fit_mean>.

=head2 drw_simulate

C<drw_simulate(\@t, \@std_dev, $mean, $walk_std_dev, $tau, $seed, \@out)> fills C<out> with a damped random walk light curve for a given seed.
A bad input throws an error object and leaves the outputs unchanged.

=head2 drw_simulate_f32

Single precision C<drw_simulate>.

=head1 ERRORS

A non-zero C status throws an object of a class under
L<Math::RiceMath::SpectralEst::Error>: C<InvalidInput>, C<Length>, C<Overflow>,
C<NullPointer> or C<Internal>. The object has C<status>, C<kind>, C<kind_name>,
C<field> and C<reason> from the C detail. A missing library throws C<LibraryNotFound>.
A call with the wrong number of arguments croaks.

=head1 LICENSE

MIT OR Apache-2.0

=cut
