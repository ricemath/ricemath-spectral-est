package main;

use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);

use Test2::V0;
use Math::RiceMath::SpectralEst;

# Given the C header, when the Perl module is read, then each C function is in the module or in the exception list.
my %EXCEPTION = (

    # A name of the C header that the module has no function for, and why.
);

my $header = "$Bin/../../capi/include/ricemath_spectral_est.h";
open my $fh, '<', $header or croak "cannot open $header: $!";
my %c_name = map { $_ => 1 } grep { !/_f32$/x } do {
    local $/ = undef;
    my $text = <$fh>;
    $text =~ m{\brm_spectralest_(\w+)\(}gx;
};
close $fh or croak 'cannot close header';

my %have  = map { $_ => 1 } @Math::RiceMath::SpectralEst::EXPORT_OK;
my $count = 0;
for my $name ( sort keys %c_name ) {

    # The forms of this language come with its own task.
    my $base = $name;
    if ( $base =~ s/_(ratio|i64)$//x && exists $c_name{$base} ) {
        next;
    }
    next if exists $EXCEPTION{$name};
    $count++;
    ok( $have{$name},         "the module has $name" );
    ok( $have{"${name}_f32"}, "the module has ${name}_f32" );
}
ok( $count > 50,              'the header gave many functions' );
ok( !$have{no_such_function}, 'the check names a missing function' );

done_testing;

1;
