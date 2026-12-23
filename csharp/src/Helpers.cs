using System;

namespace RiceMath.SpectralEst;

internal static class Helpers
{
    internal static int FrameCount(int samples, int width, int hop) =>
        width > 0 && hop > 0 && samples >= width ? 1 + ((samples - width) / hop) : 0;

    internal static long TaperScratch(long count, long n) => (count * (n + 4)) + (3 * n) + (2 * n);

    internal static T[][] Rows<T>(T[] flat, int width, int count)
    {
        var rows = new T[count][];
        for (var i = 0; i < count; i++)
        {
            rows[i] = flat.AsSpan(i * width, width).ToArray();
        }

        return rows;
    }

    internal static T[] Flatten<T>(T[][] rows)
    {
        var total = 0;
        foreach (var r in rows)
        {
            total += r.Length;
        }

        var all = new T[total];
        var k = 0;
        foreach (var r in rows)
        {
            r.CopyTo(all, k);
            k += r.Length;
        }

        return all;
    }
}
