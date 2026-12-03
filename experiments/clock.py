"""Exact combinatorial witness for a charge counter with an internal clock."""

from dataclasses import dataclass
from fractions import Fraction


@dataclass(frozen=True)
class Counter:
    triplets: int
    base: int
    span: int
    writes: int

    def __post_init__(self):
        if min(self.base, self.span, self.writes) < 1:
            raise ValueError("base, logical span and number of writes must be positive")
        if self.base + self.span + self.writes + self.width > self.triplets:
            raise ValueError("the occupied interval and phase word must fit on the ring")

    @property
    def phases(self):
        return min(self.span, self.writes) + 1

    @property
    def width(self):
        return 1 + (self.phases - 1).bit_length()

    def word(self, logical, initial, progress):
        """One translated material history, using A, 1, 0 and neutral b/c."""
        if not (0 <= logical <= self.span and 0 <= progress <= self.writes):
            raise ValueError("invalid logical state or progress")
        n = self.triplets
        start = initial - self.base - logical
        end = initial + progress
        result = ["0"] * n
        for i in range(start, end):
            result[i % n] = "1"
        result[start % n] = "A"
        phase = progress % self.phases
        marks = f"{phase:0{self.width - 1}b}{phase.bit_count() % 2}"
        for i, bit in enumerate(marks):
            result[(end + i) % n] = "bc"[int(bit)]
        return "".join(result)

    def history_words(self):
        count = self.triplets * (self.span + 1) * (self.writes + 1)
        if count > 10_000:
            raise ValueError("use a small fixture for exhaustive enumeration")
        return [
            self.word(j, initial, r)
            for j in range(self.span + 1)
            for initial in range(self.triplets)
            for r in range(self.writes + 1)
        ]

    def certify_deleted_triplets(self):
        """Check separation only. Whole-triplet loss is not the rate claim."""
        words = self.history_words()
        for site in range(self.triplets):
            if len({word[:site] + word[site + 1:] for word in words}) != len(words):
                raise ValueError(f"collision after deleting block {site}")
        return len(words)

    def one_bit_rate(self):
        """Heralded exact success in the one-known-counter-bit model."""
        return 1 - Fraction(self.span, 3 * self.triplets)

    def one_bit_rate_by_count(self, site, progress_by_origin):
        """Cross-check against binomial marginals from actual material words."""
        if len(progress_by_origin) != self.triplets:
            raise ValueError("one progress value required per origin")
        accepted = Fraction(0)
        for b, r in enumerate(progress_by_origin):
            qs = [
                Fraction(1 + (self.word(j, b, r)[site] in "1A"), 3)
                for j in range(self.span + 1)
            ]
            accepted += min(qs) + 1 - max(qs)
        return accepted / self.triplets


def main():
    small = Counter(16, 2, 2, 8)
    sample = Counter(334, 117, 100, 106)
    rate = sample.one_bit_rate()
    print(f"Small fixture: {small.certify_deleted_triplets()} distinct histories after every single-block deletion")
    print(f"Model: {3 * sample.triplets} bits, {sample.writes} scheduled writes, {sample.phases} phase labels")
    print(f"Exact heralded recovery: {rate} = {float(rate):.6%}")
    print("Contract: donor rail absent, one located bit erased, batch known, progress unknown.")


if __name__ == "__main__":
    main()
