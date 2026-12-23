/* C99 ABI coverage and a complete successful call. */
#include "ricemath_spectral_est.h"
#include <assert.h>
#include <stddef.h>

static void check_status(int32_t status)
{
    assert(status != RM_OK);
}

static void coverage(void)
{
    rm_detail detail = {0};
    { const rm_cosinewindowargs args = {0}; check_status(rm_spectralest_cosine_window(args, &detail)); }
    { const rm_polarargs args = {0}; check_status(rm_spectralest_polar(args, &detail)); }
    { const rm_kaiserargs args = {0}; check_status(rm_spectralest_kaiser(args, &detail)); }
    { const rm_coherentgainargs args = {0}; check_status(rm_spectralest_coherent_gain(args, &detail)); }
    { const rm_noisebandwidthargs args = {0}; check_status(rm_spectralest_noise_bandwidth(args, &detail)); }
    { const rm_dpssargs args = {0}; check_status(rm_spectralest_dpss(args, &detail)); }
    { const rm_welchargs args = {0}; check_status(rm_spectralest_welch(args, &detail)); }
    { const rm_welchuargs args = {0}; check_status(rm_spectralest_welch_u(args, &detail)); }
    { const rm_stftargs args = {0}; check_status(rm_spectralest_stft(args, &detail)); }
    { const rm_istftargs args = {0}; check_status(rm_spectralest_istft(args, &detail)); }
    { const rm_analyticsignalargs args = {0}; check_status(rm_spectralest_analytic_signal(args, &detail)); }
    { const rm_stftuargs args = {0}; check_status(rm_spectralest_stft_u(args, &detail)); }
    { const rm_analyticsignaluargs args = {0}; check_status(rm_spectralest_analytic_signal_u(args, &detail)); }
    { const rm_multitaperargs args = {0}; check_status(rm_spectralest_multitaper(args, &detail)); }
    { const rm_multitaperadaptiveargs args = {0}; check_status(rm_spectralest_multitaper_adaptive(args, &detail)); }
    { const rm_multitaperftestargs args = {0}; check_status(rm_spectralest_multitaper_f_test(args, &detail)); }
    { const rm_multitaperuargs args = {0}; check_status(rm_spectralest_multitaper_u(args, &detail)); }
    { const rm_lombscargleargs args = {0}; check_status(rm_spectralest_lomb_scargle(args, &detail)); }
    { const rm_fastscratchlenargs args = {0}; check_status(rm_spectralest_fast_scratch_len(args, &detail)); }
    { const rm_lombscarglefastargs args = {0}; check_status(rm_spectralest_lomb_scargle_fast(args, &detail)); }
    { const rm_lombscargleuargs args = {0}; check_status(rm_spectralest_lomb_scargle_u(args, &detail)); }
    { const rm_falsealarmprobabilityargs args = {0}; check_status(rm_spectralest_false_alarm_probability(args, &detail)); }
    { const rm_tonefrequencyargs args = {0}; check_status(rm_spectralest_tone_frequency(args, &detail)); }
    { const rm_tonefrequencyuargs args = {0}; check_status(rm_spectralest_tone_frequency_u(args, &detail)); }
    { const rm_naffargs args = {0}; check_status(rm_spectralest_naff(args, &detail)); }
    { const rm_cosinewindowargsf32 args = {0}; check_status(rm_spectralest_cosine_window_f32(args, &detail)); }
    { const rm_polarargsf32 args = {0}; check_status(rm_spectralest_polar_f32(args, &detail)); }
    { const rm_kaiserargsf32 args = {0}; check_status(rm_spectralest_kaiser_f32(args, &detail)); }
    { const rm_coherentgainargsf32 args = {0}; check_status(rm_spectralest_coherent_gain_f32(args, &detail)); }
    { const rm_noisebandwidthargsf32 args = {0}; check_status(rm_spectralest_noise_bandwidth_f32(args, &detail)); }
    { const rm_dpssargsf32 args = {0}; check_status(rm_spectralest_dpss_f32(args, &detail)); }
    { const rm_welchargsf32 args = {0}; check_status(rm_spectralest_welch_f32(args, &detail)); }
    { const rm_welchuargsf32 args = {0}; check_status(rm_spectralest_welch_u_f32(args, &detail)); }
    { const rm_stftargsf32 args = {0}; check_status(rm_spectralest_stft_f32(args, &detail)); }
    { const rm_istftargsf32 args = {0}; check_status(rm_spectralest_istft_f32(args, &detail)); }
    { const rm_analyticsignalargsf32 args = {0}; check_status(rm_spectralest_analytic_signal_f32(args, &detail)); }
    { const rm_stftuargsf32 args = {0}; check_status(rm_spectralest_stft_u_f32(args, &detail)); }
    { const rm_analyticsignaluargsf32 args = {0}; check_status(rm_spectralest_analytic_signal_u_f32(args, &detail)); }
    { const rm_multitaperargsf32 args = {0}; check_status(rm_spectralest_multitaper_f32(args, &detail)); }
    { const rm_multitaperadaptiveargsf32 args = {0}; check_status(rm_spectralest_multitaper_adaptive_f32(args, &detail)); }
    { const rm_multitaperftestargsf32 args = {0}; check_status(rm_spectralest_multitaper_f_test_f32(args, &detail)); }
    { const rm_multitaperuargsf32 args = {0}; check_status(rm_spectralest_multitaper_u_f32(args, &detail)); }
    { const rm_lombscargleargsf32 args = {0}; check_status(rm_spectralest_lomb_scargle_f32(args, &detail)); }
    { const rm_fastscratchlenargsf32 args = {0}; check_status(rm_spectralest_fast_scratch_len_f32(args, &detail)); }
    { const rm_lombscarglefastargsf32 args = {0}; check_status(rm_spectralest_lomb_scargle_fast_f32(args, &detail)); }
    { const rm_lombscargleuargsf32 args = {0}; check_status(rm_spectralest_lomb_scargle_u_f32(args, &detail)); }
    { const rm_falsealarmprobabilityargsf32 args = {0}; check_status(rm_spectralest_false_alarm_probability_f32(args, &detail)); }
    { const rm_tonefrequencyargsf32 args = {0}; check_status(rm_spectralest_tone_frequency_f32(args, &detail)); }
    { const rm_tonefrequencyuargsf32 args = {0}; check_status(rm_spectralest_tone_frequency_u_f32(args, &detail)); }
    { const rm_naffargsf32 args = {0}; check_status(rm_spectralest_naff_f32(args, &detail)); }
    { const rm_welchstreamargs args = {0}; check_status(rm_spectralest_welch_new(args, &detail)); }
    { const rm_welchstreamargs args = {0}; check_status(rm_spectralest_welch_push(args, &detail)); }
    { const rm_welchstreamargs args = {0}; check_status(rm_spectralest_welch_finish(args, &detail)); }
    { const rm_welchstreamargsf32 args = {0}; check_status(rm_spectralest_welch_new_f32(args, &detail)); }
    { const rm_welchstreamargsf32 args = {0}; check_status(rm_spectralest_welch_push_f32(args, &detail)); }
    { const rm_welchstreamargsf32 args = {0}; check_status(rm_spectralest_welch_finish_f32(args, &detail)); }

}

int main(void)
{
    double values[4] = {0};
    double staging[4] = {0};
    const rm_cosinewindowargs args = {1, 1, {values, 4, staging}};
    coverage();
    check_status(rm_spectralest_cosine_window(args, NULL) == RM_OK);
    assert(values[0] == 0.0 && values[1] == 0.5);
    assert(values[2] == 1.0 && values[3] == 0.5);
    return 0;
}
