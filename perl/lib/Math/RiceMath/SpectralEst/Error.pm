package Math::RiceMath::SpectralEst::Error;

use strict;
use warnings;

use overload
    q{""}    => \&message,
    q{bool}  => sub { return 1 },
    fallback => 1;

our $VERSION = '0.0.0';

my %CLASS_OF = (
    1 => [ 'InvalidInput', 'invalid_input' ],
    2 => [ 'Length',       'length' ],
    3 => [ 'Overflow',     'overflow' ],
    4 => [ 'NullPointer',  'null_pointer' ],
    5 => [ 'Internal',     'internal' ],
);

sub new {
    my ( $class, %fields ) = @_;
    return bless {%fields}, $class;
}

## no critic (ErrorHandling::RequireCarping) -- the thrown value is an object
sub throw {
    my ( $class, %fields ) = @_;
    die $class->new(%fields);
}

sub throw_status {
    my ( $class, $status, %fields ) = @_;
    my $entry = $CLASS_OF{$status} || [ 'Internal', 'internal' ];
    my $sub   = "Math::RiceMath::SpectralEst::Error::$entry->[0]";
    return $sub->throw( %fields, status => $status, kind => $status, kind_name => $entry->[1] );
}

sub status    { return $_[0]{status} }
sub kind      { return $_[0]{kind} }
sub kind_name { return $_[0]{kind_name} }
sub field     { return $_[0]{field} }
sub reason    { return $_[0]{reason} }
sub position  { return $_[0]{position} }
sub expected  { return $_[0]{expected} }
sub found     { return $_[0]{found} }

sub message {
    my ($self) = @_;
    return $self->{message} if defined $self->{message};
    my $name = defined $self->{kind_name} ? $self->{kind_name} : 'error';
    my $text = "ricemath spectral estimation: $name";
    $text .= " in '$self->{field}'" if defined $self->{field} && length $self->{field};
    $text .= ": $self->{reason}"    if defined $self->{reason} && length $self->{reason};
    return $text;
}

package Math::RiceMath::SpectralEst::Error::InvalidInput;
our @ISA = ('Math::RiceMath::SpectralEst::Error');

package Math::RiceMath::SpectralEst::Error::Length;
our @ISA = ('Math::RiceMath::SpectralEst::Error');

package Math::RiceMath::SpectralEst::Error::Overflow;
our @ISA = ('Math::RiceMath::SpectralEst::Error');

package Math::RiceMath::SpectralEst::Error::NullPointer;
our @ISA = ('Math::RiceMath::SpectralEst::Error');

package Math::RiceMath::SpectralEst::Error::Internal;
our @ISA = ('Math::RiceMath::SpectralEst::Error');

package Math::RiceMath::SpectralEst::Error::LibraryNotFound;
our @ISA = ('Math::RiceMath::SpectralEst::Error');

1;

__END__

=head1 NAME

Math::RiceMath::SpectralEst::Error - error classes of the spectral estimation binding

=head1 DESCRIPTION

A function of L<Math::RiceMath::SpectralEst> throws an object of one of these
classes when the C library returns a non-zero status. Each class has the base
class C<Math::RiceMath::SpectralEst::Error>. The object stringifies to its message.

The classes are C<InvalidInput> (status 1), C<Length> (2), C<Overflow> (3),
C<NullPointer> (4), C<Internal> (5) and C<LibraryNotFound>, all under
C<Math::RiceMath::SpectralEst::Error::>.

=head1 METHODS

=head2 throw

Makes an object from the fields and dies with it.

=head2 throw_status

Throws the class of a C status code, with the fields of the C detail.

=head2 status

The C status code.

=head2 kind

The kind of the C detail.

=head2 kind_name

The name of the kind.

=head2 field

The name of the argument in the C detail.

=head2 reason

The reason text in the C detail.

=head2 position

The position of an element, when known. Else undef.

=head2 expected

The expected number, when known. Else undef.

=head2 found

The found number, when known. Else undef.

=head2 message

The text of the error.

=head2 new

Makes an object from the fields.

=head1 LICENSE

MIT OR Apache-2.0

=cut
