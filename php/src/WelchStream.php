<?php

declare(strict_types=1);

namespace RiceMath\SpectralEst;

/** A Welch estimate of a long series, built from blocks. Use one object in one thread. */
final class WelchStream
{
    /** @var list<float> */
    private array $samples = [];
    private int $segments = 0;

    /**
     * Start a stream.
     *
     * @param list<float> $window
     */
    public function __construct(
        private readonly float $rate,
        private readonly array $window,
        private readonly int $overlap,
        private readonly Detrend $detrend,
        private readonly Scaling $scaling,
        private readonly bool $single = false,
    ) {
        $this->run('new', []);
    }

    /**
     * Add a block of samples.
     *
     * @param list<float> $block
     */
    public function push(array $block): void
    {
        $this->run('push', $block);
        $this->samples = array_merge($this->samples, array_values($block));
    }

    /**
     * End the series. Return the one-sided power of each bin.
     *
     * @return list<float>
     */
    public function finish(): array
    {
        return $this->run('finish', [])['power'];
    }

    /** The number of segments that the last call to finish used. */
    public function segments(): int
    {
        return $this->segments;
    }

    /**
     * @param list<float> $block
     * @return array<string, list<mixed>>
     */
    private function run(string $op, array $block): array
    {
        $w = count($this->window);
        $element = $this->single ? 'f32' : 'f64';
        $archive = $op === 'push' ? array_merge($this->samples, array_values($block)) : $this->samples;
        $used = $op === 'finish' ? count($this->samples) : ($op === 'push' ? count($this->samples) : 0);
        $r = SpectralEst::welchStreamCall($op, $this->single, [
            'rate' => ['s', $this->rate],
            'overlap' => ['s', $this->overlap],
            'detrend' => ['s', $this->detrend->value],
            'scaling' => ['s', $this->scaling->value],
            'window' => ['v', $element, $this->window],
            'x' => ['v', $element, $op === 'push' ? $block : []],
            'archive' => ['b', $element, count($archive), $archive],
            'used' => ['b', 'usize', 1, [$used]],
            'result' => ['b', 'usize', 1],
            'power' => ['b', $element, intdiv($w, 2) + 1],
            'scratch' => ['b', $element, $w + ($this->single ? 6 : 2) * $w],
        ]);
        if ($op === 'finish') {
            $this->segments = $r['result'][0];
        }
        return $r;
    }
}
