package Math::RiceMath::ArchGeom::Error;
use strict;
use warnings;
use Carp qw(croak);
use overload q{""} => 'message', fallback => 1;
my @kinds = qw(UnknownError InvalidInput NotFinite NullPointer Panic UnknownError);

sub throw {
    my ( $class, $status, $detail ) = @_;
    my $kind = $status & 255;
    my %data = (
        status    => $status,
        kind      => $kind,
        kind_name => $detail->{kind_name},
        field     => $detail->{field},
        reason    => $detail->{reason},
        position  => $status >= 256 ? int( $status / 256 ) - 1 : undef
    );
    my $bit = 1;
    for my $name (qw(expected found index expected_value found_value)) {
        $data{$name} = $detail->{$name} if $detail->{set} & $bit;
        $bit *= 2;
    }
    my $type = $class . '::' . ( $kinds[$kind] // 'UnknownError' );
    croak bless \%data, $type;
}

sub message {
    my ($self) = @_;
    return $self->{message} // join q{: }, $self->{kind_name}, $self->{field}, $self->{reason};
}
for my $name (
    qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install fixed accessors.
    *{$name} = sub { return $_[0]->{$name}; };
}
for my $name (qw(InvalidInput NotFinite NullPointer Panic UnknownError LibraryNotFound)) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Register fixed subclasses.
    @{ __PACKAGE__ . '::' . $name . '::ISA' } = (__PACKAGE__);
}
1;
__END__
=head1 NAME

Math::RiceMath::ArchGeom::Error - Caller-owned C error details

=head1 DESCRIPTION

Exceptions stringify to their message. Accessors status, kind, kind_name, field,
reason and position describe the C failure. Position is zero based, or undefined
for a kind-only status. expected, found, index, expected_value and found_value
are defined only when the corresponding detail set bit is present.

=head1 CLASSES

InvalidInput, NotFinite, NullPointer, Panic and UnknownError inherit from this
class. LibraryNotFound reports library search paths. C failures are raised by
throw(status, detail_hash). Each exception owns its details.

=cut
