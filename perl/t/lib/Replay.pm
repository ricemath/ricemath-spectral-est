package Replay;

use strict;
use warnings;
use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::SpectralEst qw(
    cosine_window kaiser dpss welch stft analytic_signal multitaper multitaper_adaptive
    multitaper_f_test lomb_scargle tone_frequency polar
);

our @EXPORT_OK = qw(read_results replay_line dbits bits_double fbits bits_float FUNCTIONS);

# The public sub of each function name of the results file.
my %SUB = (
    cosine_window       => \&cosine_window,
    kaiser              => \&kaiser,
    dpss                => \&dpss,
    dpss_ratios         => \&dpss,
    welch               => \&welch,
    stft                => \&stft,
    analytic_signal     => \&analytic_signal,
    multitaper          => \&multitaper,
    multitaper_adaptive => \&multitaper_adaptive,
    multitaper_f_test   => \&multitaper_f_test,
    lomb_scargle        => \&lomb_scargle,
    tone                => \&tone_frequency,
    polar               => \&polar,
);

# The position of the integer arguments of each function (0 from the first argument).
my %INTEGER_AT = (
    cosine_window       => [2],
    kaiser              => [1],
    dpss                => [ 0, 2 ],
    dpss_ratios         => [ 0, 2 ],
    welch               => [ 1, 2 ],
    stft                => [ 0, 1 ],
    analytic_signal     => [],
    multitaper          => [2],
    multitaper_adaptive => [2],
    multitaper_f_test   => [2],
    lomb_scargle        => [ 0, 1 ],
    tone                => [0],
    polar               => [],
);

my $COSINE_INDEX = {
    rectangular     => 0,
    hann            => 1,
    hamming         => 2,
    blackman        => 3,
    blackman_harris => 4,
    flat_top        => 5,
};

sub FUNCTIONS { my @names = sort keys %SUB; return @names }

sub dbits       { my ($v) = @_; return sprintf '%016x', unpack 'Q<', pack 'd<', $v }
sub bits_double { my ($h) = @_; return unpack 'd>', pack 'H16', $h }
sub fbits       { my ($v) = @_; return sprintf '%08x', unpack 'L<', pack 'f<', $v }
sub bits_float  { my ($h) = @_; return unpack 'f>', pack 'H8', $h }

sub _slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot read $path: $!";
    chomp( my @all = <$fh> );
    close $fh or croak "cannot close $path: $!";
    return @all;
}

# Reads the results file: { lines => [ {...} ], end => N or undef }.
sub read_results {
    my ($path) = @_;
    my @records = _slurp($path);
    my ( @lines, $end );
    for my $text (@records) {
        my @f = split /[\t ]/x, $text, -1;
        if ( $f[0] eq 'R' ) {
            my ( $name, $case ) = split /:/x, $f[3];
            push @lines,
                {
                type   => $f[1],
                name   => $name,
                case   => $case,
                args   => $f[4],
                result => $f[5],
                status => $f[6],
                detail => $f[7],
                };
        }
        elsif ( $f[0] eq 'END' ) {
            $end = $f[1];
        }
    }
    return { lines => \@lines, end => $end };
}

# One argument list: integer 'iN', text 'tHEX', list 'n<len>' then bits, number bits.
sub _items {
    my ( $text, $name ) = @_;
    my @raw    = split /,/x, $text;
    my %is_int = map { $_ => 1 } @{ $INTEGER_AT{$name} };
    my @args;
    my $position = 0;
    while (@raw) {
        my $item = shift @raw;
        if ( $item =~ /^i(-?\d+)$/x ) {
            push @args, 0 + $1;
        }
        elsif ( $item =~ /^t([0-9a-f]*)$/x ) {
            push @args, pack 'H*', $1;
        }
        elsif ( $item =~ /^n(\d+)$/x ) {
            my @list = map { bits_double($_) } splice @raw, 0, $1;
            push @args, \@list;
        }
        else {
            croak "integer expected at $position" if $is_int{$position};
            push @args, bits_double($item);
        }
        $position++;
    }
    return @args;
}

sub _zeros { my ($n) = @_; return [ (0) x $n ] }

sub _flat {
    my ($items) = @_;
    return map { ( $_->{re}, $_->{im} ) } @{$items};
}

sub _complex {
    my ($n) = @_;
    return [ map { { re => 0, im => 0 } } 1 .. $n ];
}

sub _hex {
    my ($list) = @_;
    return map { dbits($_) } @{$list};
}

# The value of a fixture row, by its line number in the fixture file.
sub fixture_value {
    my ( $fixtures, $case ) = @_;
    my @all  = _slurp($fixtures);
    my $text = $all[ $case - 1 ];
    croak "no fixture line $case" unless defined $text;
    return ( split /\t/x, $text )[3];
}

sub _phasor {
    my ( $amplitude, $angle ) = @_;
    return { re => $amplitude * cos $angle, im => $amplitude * sin $angle };
}

sub _run_tone {
    my ( $row, $fixtures, @a ) = @_;

    # The signal comes from the fixture frequency, as in the Rust program.
    my ( $n, $amplitude, $phase ) = @a;
    my $f   = fixture_value( $fixtures, $row->{case} );
    my $tau = 8 * atan2 1, 1;
    my @x   = map { _phasor( $amplitude, $tau * ( $f * $_ + $phase ) ) } 0 .. $n - 1;
    return dbits( tone_frequency( \@x, _complex($n) ) );
}

sub _run_welch {
    my @a = @_;
    my ( $rate, $n, $overlap, $win, $detrend, $scaling, $x ) = @a;
    my $window = _zeros($n);
    cosine_window( ( $win eq 'hann' ? 1 : 0 ), 1, $window );
    my $power   = _zeros( int( $n / 2 ) + 1 );
    my $options = {
        overlap => $overlap,
        detrend => ( $detrend eq 'none'    ? 0 : 1 ),
        scaling => ( $scaling eq 'density' ? 0 : 1 ),
    };
    welch( $x, $rate, $window, $options, $power, _zeros( 3 * $n ) );
    return _hex($power);
}

sub _run_frames {
    my ( $name, $want, @a ) = @_;
    if ( $name eq 'stft' ) {
        my ( $n, $hop, $x ) = @a;
        my $window = _zeros($n);
        cosine_window( 1, 1, $window );
        my $out = _complex( $want / 2 );
        stft( $x, $window, $hop, $out, _complex( 2 * $n ) );
        return map { dbits($_) } _flat($out);
    }
    my ($x) = @a;
    my $out = _complex( scalar @{$x} );
    analytic_signal( $x, $out, _complex( 2 * @{$x} ) );
    return map { dbits($_) } _flat($out);
}

sub _run_taper {
    my ( $name, @a ) = @_;
    if ( $name eq 'cosine_window' ) {
        my $out = _zeros( $a[2] );
        cosine_window( $COSINE_INDEX->{ $a[0] }, ( $a[1] eq 'periodic' ? 1 : 0 ), $out );
        return _hex($out);
    }
    if ( $name eq 'kaiser' ) {
        my $out = _zeros( $a[1] );
        kaiser( $a[0], $out );
        return _hex($out);
    }
    my ( $n,   $nw,     $k )    = @a;
    my ( $out, $ratios, $work ) = ( _zeros( $n * $k ), _zeros($k), _zeros( 3 * $n ) );
    dpss( $nw, $k, $out, $ratios, $work );
    return _hex( $name eq 'dpss' ? $out : $ratios );
}

sub _run_multitaper {
    my ( $name, $rate, $nw, $k, $x ) = @_;
    my $n       = scalar @{$x};
    my $out     = _zeros( int( $n / 2 ) + 1 );
    my $scratch = _zeros( $k * ( $n + 4 ) + 5 * $n );
    my $tapers  = { half_bandwidth => $nw, count => $k };
    my $sub     = $SUB{$name};
    $sub->( $x, $rate, $tapers, $out, $scratch );
    return _hex($out);
}

# Runs one line through the public sub. Returns the result bits, as a list of hex strings.
sub _run {
    my ( $row, $fixtures ) = @_;
    my $name = $row->{name};
    my @a    = _items( $row->{args}, $name );
    my $want = scalar split /,/x, $row->{result};
    croak "no replay for $name" unless $SUB{$name};
    return _run_taper( $name, @a )          if $name =~ /^(?:cosine_window|kaiser|dpss)/x;
    return _run_welch(@a)                   if $name eq 'welch';
    return _run_frames( $name, $want, @a )  if $name eq 'stft' || $name eq 'analytic_signal';
    return _run_multitaper( $name, @a )     if $name =~ /^multitaper/x;
    return _run_tone( $row, $fixtures, @a ) if $name eq 'tone';

    if ( $name eq 'lomb_scargle' ) {
        my ( $terms, $fit, $t, $y, $s, $f ) = @a;
        my $power = _zeros( scalar @{$f} );
        lomb_scargle( $t, $y, $s, $f, { terms => $terms, fit_mean => $fit }, $power );
        return _hex($power);
    }
    my ( $re, $im, $vr, $vi, $cov ) = @a;
    my $p = polar( { re => $re, im => $im }, { re => $vr, im => $vi, covariance => $cov } );
    return map { dbits( $p->{$_} ) } qw(amplitude amplitude_std_dev phase phase_std_dev);
}

# Replays one line: returns { status, result (joined bits), detail }.
sub replay_line {
    my ( $row, $fixtures ) = @_;
    my @bits;
    my $ok = eval { @bits = _run( $row, $fixtures ); 1 };
    if ( !$ok ) {
        my $error  = $@;
        my $status = ref $error && $error->can('status') ? $error->status : 255;
        my $detail = ref $error && $error->can('field')  ? $error->field  : q{-};
        return { status => $status, result => q{-}, detail => $detail };
    }
    return { status => 0, result => ( @bits ? join( q{,}, @bits ) : q{-} ), detail => q{-} };
}

1;

__END__

=head1 NAME

Replay - replay of the fixture results file through Math::RiceMath::SpectralEst

=head1 DESCRIPTION

C<read_results> reads the file that the Rust core program writes. C<replay_line> runs one
C<R> line through the public subs and returns the status, the result bits and the detail.

=cut
