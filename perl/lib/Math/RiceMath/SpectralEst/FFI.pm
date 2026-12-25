package Math::RiceMath::SpectralEst::FFI;

use strict;
use warnings;

use Carp           ();
use Cwd            ();
use File::Basename ();
use File::Spec     ();
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer ();
use FFI::Platypus::Record ();
use Math::RiceMath::SpectralEst::Error;

our $VERSION = '0.1.0';

my $platypus;
my $detail_class = 'Math::RiceMath::SpectralEst::FFI::Detail';

# Element letters of a buffer: the fields of one element, or none for a plain number.
my %ELEMENT = (
    C => [qw(re im)],
    T => [qw(frequency std_dev)],
    P => [qw(amplitude amplitude_std_dev phase phase_std_dev)],
    V => [qw(re im covariance)],
);

# Tokens that stand for several fields of one hash reference: [field, kind, hash key].
my %EXPAND = (
    K => [ [ half_bandwidth => 'F', 'half_bandwidth' ], [ taper_count => 'S', 'count' ] ],
    X => [
        [ uncertainty_std_dev => 'bF', 'std_dev' ],
        [ bias                => 'bF', 'bias' ],
        [ degrees_of_freedom  => 'bF', 'degrees_of_freedom' ]
    ],
    Y => [ [ uncertainty_std_dev => 'bF', 'std_dev' ], [ bias     => 'bF', 'bias' ] ],
    L => [ [ terms               => 'S',  'terms' ],   [ fit_mean => 'U',  'fit_mean' ] ],
    W => [
        [ overlap => 'S', 'overlap' ],
        [ detrend => 'U', 'detrend' ],
        [ scaling => 'U', 'scaling' ]
    ],
);

sub library_candidates {
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $here = File::Basename::dirname( Cwd::abs_path(__FILE__) );
    my $root = Cwd::abs_path( File::Spec->catdir( $here, ('..') x 5 ) );
    my $built
        = File::Spec->catfile( $root, 'target', 'release', "libricemath_spectral_est_capi.$ext" );
    return ( $ENV{RICEMATH_SPECTRAL_EST_LIB}, $built );
}

sub library_path {
    my ( $env, $built ) = library_candidates();
    return $env   if defined $env && length $env && -f $env;
    return $built if -f $built;
    my $named = defined $env && length $env ? $env : 'RICEMATH_SPECTRAL_EST_LIB (not set)';
    Math::RiceMath::SpectralEst::Error::LibraryNotFound->throw(
        reason  => "library not found in $named or $built",
        message => "ricemath spectral estimation library not found: tried $named and $built",
    );
    return;
}

sub _record_class {
    my ( $class, @fields ) = @_;
    my $ffi    = platypus();
    my $layout = join q{, }, map {"'$_->[0]' => '$_->[1]'"} @fields;
    ## no critic (BuiltinFunctions::ProhibitStringyEval) -- a record class needs a literal package
    ## no critic (ErrorHandling::RequireCheckingReturnValueOfEval) -- the value 1 is tested next line
    my $ok = eval "package $class; FFI::Platypus::Record::record_layout_1(\$ffi, $layout); 1";
    Carp::croak("record layout of $class failed: $@") unless $ok;
    return $class;
}

sub platypus {
    return $platypus if $platypus;
    my $ffi = FFI::Platypus->new( api => 2, lib => [ library_path() ] );
    $platypus = $ffi;
    _record_class(
        $detail_class,
        [ sint32        => 'kind' ],
        [ 'string(64)'  => 'argument' ],
        [ 'string(256)' => 'reason' ],
    );
    return $platypus;
}

sub _letter {
    my ( $element, $prec ) = @_;
    return 'Q' if $element eq 'S';
    return 'd' if $element eq 'D' || $prec eq 'f64';
    return 'f';
}

sub _pack_elements {
    my ( $element, $prec, $items ) = @_;
    my $names  = $ELEMENT{$element};
    my @values = $names ? ( map { @{$_}{ @{$names} } } @{$items} ) : @{$items};
    return pack( _letter( $element, $prec ) . q{*}, @values );
}

sub _unpack_elements {
    my ( $element, $prec, $bytes ) = @_;
    my @values = unpack _letter( $element, $prec ) . q{*}, $bytes;
    my $names  = $ELEMENT{$element};
    return \@values unless $names;
    my @items;
    while (@values) {
        my %item;
        @item{ @{$names} } = splice @values, 0, scalar @{$names};
        push @items, \%item;
    }
    return \@items;
}

# A token is "name:kind". Kinds: F float, S size_t, U uint32, N uint64, Z complex, V complex variance,
# K tapers (half_bandwidth, count), X and Y uncertainty buffers, L Lomb-Scargle options
# (terms, fit_mean), W Welch options (overlap, detrend, scaling), vE view, bE buffer, rE result
# buffer. An element letter E is F float, D double, C complex, V complex variance, S size_t,
# T tone result or P polar result.
sub _slots {
    my ( $tokens, $prec ) = @_;
    my @slots;
    my $index = 0;
    for my $token ( @{$tokens} ) {
        my ( $name, $kind ) = split /:/x, $token;
        if ( $EXPAND{$kind} ) {
            push @slots, map { [ @{$_}[ 0, 1 ], $index, $_->[2] ] } @{ $EXPAND{$kind} };
        }
        else {
            push @slots, [ $name, $kind, $kind =~ /^r/x ? undef : $index, undef ];
        }
        $index++ unless $kind =~ /^r/x;
    }
    return \@slots;
}

sub _float_fields {
    my ( $float, $name, @parts ) = @_;
    return map { [ $float => "${name}_$_" ] } @parts;
}

sub _layout {
    my ( $slots, $prec ) = @_;
    my $float  = $prec eq 'f32' ? 'float' : 'double';
    my %scalar = ( F => $float, S => 'size_t', U => 'uint32', N => 'uint64' );
    my @fields;
    for my $slot ( @{$slots} ) {
        my ( $name, $kind ) = @{$slot};
        if    ( $scalar{$kind} ) { push @fields, [ $scalar{$kind} => $name ] }
        elsif ( $kind eq 'Z' )   { push @fields, _float_fields( $float, $name, qw(re im) ) }
        elsif ( $kind eq 'V' ) {
            push @fields, _float_fields( $float, $name, qw(re im covariance) );
        }
        else {
            push @fields, [ opaque => "${name}_data" ], [ size_t => "${name}_len" ];
            push @fields, [ opaque => "${name}_staging" ] unless $kind =~ /^v/x;
        }
    }
    return @fields;
}

# Sets the fields of one slot. A buffer pushes a post step that copies the data back.
sub _fill {
    my ( $slot, $value, $prec, $state ) = @_;
    my ( $name, $kind ) = @{$slot};
    my $rec = $state->{rec};
    if ( $kind =~ /^[FSUN]$/x ) { $rec->{$name} = $value; return }
    if ( $kind eq 'Z' || $kind eq 'V' ) {
        my @keys = $kind eq 'Z' ? qw(re im) : qw(re im covariance);
        $rec->{"${name}_$_"} = $value->{$_} for @keys;
        return;
    }
    my $element = substr $kind, 1, 1;
    my $items   = $kind =~ /^r/x ? [ _zero_item($element) ] : $value;
    my $data    = _pack_elements( $element, $prec, $items );
    my $staging = "\0" x length $data;
    push @{ $state->{keep} }, \$data, \$staging;
    my ($data_ptr) = FFI::Platypus::Buffer::scalar_to_buffer($data);
    $rec->{"${name}_data"} = $data_ptr;
    $rec->{"${name}_len"}  = scalar @{$items};
    return if $kind =~ /^v/x;
    my ($staging_ptr) = FFI::Platypus::Buffer::scalar_to_buffer($staging);
    $rec->{"${name}_staging"} = $staging_ptr;
    push @{ $state->{post} }, [ $kind, $value, \$data, $name ];
    return;
}

sub _zero_item {
    my ($element) = @_;
    my $names = $ELEMENT{$element};
    return 0 unless $names;
    return { map { $_ => 0 } @{$names} };
}

sub _finish {
    my ( $state, $prec ) = @_;
    my $result;
    for my $post ( @{ $state->{post} } ) {
        my ( $kind, $value, $data_ref ) = @{$post};
        my $items = _unpack_elements( substr( $kind, 1, 1 ), $prec, ${$data_ref} );
        if   ( $kind =~ /^r/x ) { $result   = $items->[0] }
        else                    { @{$value} = @{$items} }
    }
    return $result;
}

sub _text {
    my ($value) = @_;
    $value =~ s/\0.*//sx;
    return $value;
}

sub _throw_detail {
    my ( $status, $detail ) = @_;
    my %text = map { $_ => _text( $detail->$_ ) } qw(argument reason);
    return Math::RiceMath::SpectralEst::Error->throw_status(
        $status,
        field  => $text{argument},
        reason => $text{reason}
    );
}

sub _arguments {
    my ( $slots, $args, $prec ) = @_;
    my $state = { rec => {}, keep => [], post => [] };
    for my $slot ( @{$slots} ) {
        my $value = $slot->[2];
        if ( defined $value ) {
            $value = $args->[$value];
            $value = $value->{ $slot->[3] } if defined $slot->[3];
        }
        _fill( $slot, $value, $prec, $state );
    }
    return $state;
}

sub make_function {
    my ( $name, $cname, $tokens, $prec ) = @_;
    my $slots = _slots( $tokens, $prec );
    my $count = scalar grep { $_ !~ /:r/x } @{$tokens};
    my $class = 'Math::RiceMath::SpectralEst::FFI::Args::' . $cname;
    my $ffi   = platypus();
    _record_class( $class, _layout( $slots, $prec ) );
    my $call
        = $ffi->function( $cname => [ "record($class)", "record($detail_class)*" ] => 'sint32' );
    return sub {
        Carp::croak("$name takes $count arguments") unless @_ == $count;
        my $state  = _arguments( $slots, \@_, $prec );
        my $detail = $detail_class->new;
        my $status = $call->call( $class->new( %{ $state->{rec} } ), $detail );
        _throw_detail( $status, $detail ) if $status;
        my $result = _finish( $state, $prec );
        return defined $result ? $result : 1;
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::SpectralEst::FFI - internal FFI::Platypus plumbing of the spectral estimation binding

=head1 DESCRIPTION

This module is internal. It finds the C library, makes the record classes and
makes one Perl function for each line of the table in L<Math::RiceMath::SpectralEst>.

=head1 FUNCTIONS

=head2 library_candidates

The two places of the library: the C<RICEMATH_SPECTRAL_EST_LIB> path and the
release build under the repository root.

=head2 library_path

The path of the library. Throws C<Math::RiceMath::SpectralEst::Error::LibraryNotFound>
that names both places when none exists.

=head2 platypus

The shared L<FFI::Platypus> object, with the C error detail record.

=head2 make_function

Makes the code reference of one function from its name, C name, tokens and precision.

=head1 LICENSE

MIT OR Apache-2.0

=cut
