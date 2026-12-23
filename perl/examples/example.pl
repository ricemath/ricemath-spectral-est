package main;

use strict;
use warnings;
use Math::RiceMath::SpectralEst qw(kaiser coherent_gain noise_bandwidth polar stft);

# A constant window has an exact gain and noise bandwidth.
my @window = (2) x 4;
printf "coherent_gain: %.1f\n",   coherent_gain( \@window );
printf "noise_bandwidth: %.1f\n", noise_bandwidth( \@window );

# A Kaiser window with beta 0 is rectangular.
my @taper = (0) x 5;
kaiser( 0, \@taper );
print 'kaiser: ', join( q{ }, map { sprintf '%.1f', $_ } @taper ), "\n";

# Amplitude of 3 + 4i with no variance.
my $p = polar( { re => 3, im => 4 }, { re => 0, im => 0, covariance => 0 } );
printf "polar amplitude: %.1f\n", $p->{amplitude};

# STFT of four samples with a two-sample window and hop 2.
my @x      = ( 1, 0, 1, 0 );
my @out    = ( { re => 0, im => 0 } ) x 4;
my @scr    = ( { re => 0, im => 0 } ) x 4;
my $frames = stft( \@x, [ 1, 1 ], 2, \@out, \@scr );
print "stft frames: $frames\n";

# An empty output array is an error. The error object has a class and a status.
my $ok  = eval { kaiser( 5, [] ); 1 };
my $err = $@;
if ( !$ok && ref $err && $err->isa('Math::RiceMath::SpectralEst::Error') ) {
    printf "error: %s (status %d)\n", ref($err) =~ s/.*:://xmsr, $err->status;
}

1;
