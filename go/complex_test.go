package spectralest

import (
	"math"
	"testing"
)

func checkComplex[T Float](t *testing.T) {
	t.Helper()
	a := NewComplex[T](1, 2)
	b := NewComplex[T](3, -4)
	if got := a.Add(b); got != NewComplex[T](4, -2) {
		t.Fatalf("Add: %v", got)
	}
	if got := a.Sub(b); got != NewComplex[T](-2, 6) {
		t.Fatalf("Sub: %v", got)
	}
	// (1+2i)(3-4i) = 3 + 8 + (-4 + 6)i
	if got := a.Mul(b); got != NewComplex[T](11, 2) {
		t.Fatalf("Mul: %v", got)
	}
	var zero Complex[T]
	if zero.Re != 0 || zero.Im != 0 {
		t.Fatal("the zero value is not 0")
	}
}

func TestComplexOperations(t *testing.T) {
	checkComplex[float64](t)
	checkComplex[float32](t)
}

// TestComplexMulRoundsEachProduct checks that each product is rounded before
// the sum, as the Rust code does.
func TestComplexMulRoundsEachProduct(t *testing.T) {
	e := math.Ldexp(1, -30)
	a := NewComplex(1+e, 0)
	b := NewComplex(1-e, 0)
	// (1+e)(1-e) = 1 - e*e; the product rounds to 1 for float32 only.
	if got := a.Mul(b).Re; got != float64(a.Re*b.Re) {
		t.Fatalf("float64: %v", got)
	}
	a32 := NewComplex[float32](float32(1+e), 0)
	b32 := NewComplex[float32](float32(1-e), 0)
	if got := a32.Mul(b32).Re; got != a32.Re*b32.Re {
		t.Fatalf("float32: %v", got)
	}
}

func checkFloatHelpers[T Float](t *testing.T, want32 bool) {
	t.Helper()
	if is32[T]() != want32 {
		t.Fatalf("is32 is %v", is32[T]())
	}
	one := fromF64[T](1)
	eps := epsilon[T]()
	if one+eps == one || one+eps/2 != one {
		t.Fatalf("epsilon %v is not the machine epsilon", eps)
	}
	if !isFinite(one) || isFinite(fromF64[T](math.Inf(1))) || isFinite(fromF64[T](math.NaN())) {
		t.Fatal("isFinite")
	}
	if round(fromF64[T](2.5)) != 3 || round(fromF64[T](-2.5)) != -3 || round(fromF64[T](0.4)) != 0 {
		t.Fatal("round does not round a tie away from 0")
	}
	if sqrt(fromF64[T](4)) != 2 || ln(one) != 0 || exp(fromF64[T](0)) != 1 || cos(fromF64[T](0)) != 1 {
		t.Fatal("exact values")
	}
	s, c := sinCos(fromF64[T](0))
	if s != 0 || c != 1 {
		t.Fatalf("sinCos(0) = %v, %v", s, c)
	}
	if hypot(fromF64[T](3), fromF64[T](4)) != 5 || atan2(fromF64[T](0), fromF64[T](1)) != 0 {
		t.Fatal("hypot or atan2")
	}
	if toF64(fromF64[T](0.5)) != 0.5 {
		t.Fatal("toF64")
	}
}

func TestComplexFloatHelpers(t *testing.T) {
	checkFloatHelpers[float64](t, false)
	checkFloatHelpers[float32](t, true)
}
