/* DO NOT EDIT. Made by tools/gen_php.py from the C header. */
enum { RM_OK=0, RM_INVALID_INPUT=1, RM_LENGTH=2, RM_OVERFLOW=3,
       RM_NULL_POINTER=4, RM_INTERNAL=5 };
typedef struct { int64_t num; int64_t den; } rm_ratio;
typedef struct { int32_t kind; uint8_t argument[64]; uint8_t reason[256]; } rm_detail;
typedef struct { double re, im; } rm_complex_f64;
typedef struct { double re, im, covariance; } rm_complexvariance_f64;
typedef struct { double amplitude, amplitude_std_dev, phase, phase_std_dev; } rm_polar_f64;
typedef struct { double frequency, std_dev; } rm_toneresult_f64;
typedef struct { float re, im; } rm_complex_f32;
typedef struct { float re, im, covariance; } rm_complexvariance_f32;
typedef struct { float amplitude, amplitude_std_dev, phase, phase_std_dev; } rm_polar_f32;
typedef struct { float frequency, std_dev; } rm_toneresult_f32;
typedef struct { const double *data; size_t len; } rm_view_f64;
typedef struct { double *data; size_t len; double *staging; } rm_buffer_f64;
typedef struct { const float *data; size_t len; } rm_view_f32;
typedef struct { float *data; size_t len; float *staging; } rm_buffer_f32;
typedef struct { const size_t *data; size_t len; } rm_view_usize;
typedef struct { size_t *data; size_t len; size_t *staging; } rm_buffer_usize;
typedef struct { const uint64_t *data; size_t len; } rm_view_u64;
typedef struct { uint64_t *data; size_t len; uint64_t *staging; } rm_buffer_u64;
typedef struct { const rm_complex_f64 *data; size_t len; } rm_view_complex_f64;
typedef struct { rm_complex_f64 *data; size_t len; rm_complex_f64 *staging; } rm_buffer_complex_f64;
typedef struct { const rm_complex_f32 *data; size_t len; } rm_view_complex_f32;
typedef struct { rm_complex_f32 *data; size_t len; rm_complex_f32 *staging; } rm_buffer_complex_f32;
typedef struct { const rm_complexvariance_f64 *data; size_t len; } rm_view_complexvariance_f64;
typedef struct { rm_complexvariance_f64 *data; size_t len; rm_complexvariance_f64 *staging; } rm_buffer_complexvariance_f64;
typedef struct { const rm_complexvariance_f32 *data; size_t len; } rm_view_complexvariance_f32;
typedef struct { rm_complexvariance_f32 *data; size_t len; rm_complexvariance_f32 *staging; } rm_buffer_complexvariance_f32;
typedef struct { const rm_polar_f64 *data; size_t len; } rm_view_polar_f64;
typedef struct { rm_polar_f64 *data; size_t len; rm_polar_f64 *staging; } rm_buffer_polar_f64;
typedef struct { const rm_polar_f32 *data; size_t len; } rm_view_polar_f32;
typedef struct { rm_polar_f32 *data; size_t len; rm_polar_f32 *staging; } rm_buffer_polar_f32;
typedef struct { const rm_toneresult_f64 *data; size_t len; } rm_view_toneresult_f64;
typedef struct { rm_toneresult_f64 *data; size_t len; rm_toneresult_f64 *staging; } rm_buffer_toneresult_f64;
typedef struct { const rm_toneresult_f32 *data; size_t len; } rm_view_toneresult_f32;
typedef struct { rm_toneresult_f32 *data; size_t len; rm_toneresult_f32 *staging; } rm_buffer_toneresult_f32;
typedef struct {
    uint32_t window;
    uint32_t symmetry;
    rm_buffer_f64 out;
} rm_cosinewindowargs;
typedef struct {
    rm_complex_f64 value;
    rm_complexvariance_f64 variance;
    rm_buffer_polar_f64 result;
} rm_polarargs;
typedef struct {
    double beta;
    rm_buffer_f64 out;
} rm_kaiserargs;
typedef struct {
    rm_view_f64 window;
    rm_buffer_f64 result;
} rm_coherentgainargs;
typedef struct {
    rm_view_f64 window;
    rm_buffer_f64 result;
} rm_noisebandwidthargs;
typedef struct {
    double half_bandwidth;
    size_t count;
    rm_buffer_f64 out;
    rm_buffer_f64 ratios;
    rm_buffer_f64 work;
} rm_dpssargs;
typedef struct {
    rm_view_f64 x;
    double rate;
    rm_view_f64 window;
    size_t overlap;
    uint32_t detrend;
    uint32_t scaling;
    rm_buffer_f64 power;
    rm_buffer_f64 scratch;
} rm_welchargs;
typedef struct {
    rm_view_f64 x;
    rm_view_f64 std_dev;
    double rate;
    rm_view_f64 window;
    size_t overlap;
    uint32_t detrend;
    uint32_t scaling;
    rm_buffer_f64 power;
    rm_buffer_f64 uncertainty_std_dev;
    rm_buffer_f64 bias;
    rm_buffer_f64 degrees_of_freedom;
    rm_buffer_f64 scratch;
} rm_welchuargs;
typedef struct {
    rm_view_f64 x;
    rm_view_f64 window;
    size_t hop;
    rm_buffer_complex_f64 out;
    rm_buffer_complex_f64 scratch;
    rm_buffer_usize result;
} rm_stftargs;
typedef struct {
    rm_view_complex_f64 x;
    rm_view_f64 window;
    size_t hop;
    rm_buffer_f64 out;
    rm_buffer_complex_f64 scratch;
    rm_buffer_usize result;
} rm_istftargs;
typedef struct {
    rm_view_f64 x;
    rm_buffer_complex_f64 out;
    rm_buffer_complex_f64 scratch;
} rm_analyticsignalargs;
typedef struct {
    rm_view_f64 x;
    rm_view_f64 std_dev;
    rm_view_f64 window;
    size_t hop;
    rm_buffer_complex_f64 out;
    rm_buffer_complexvariance_f64 variance;
    rm_buffer_complex_f64 scratch;
    rm_buffer_usize result;
} rm_stftuargs;
typedef struct {
    rm_view_f64 x;
    rm_view_f64 std_dev;
    rm_buffer_complex_f64 out;
    rm_buffer_complexvariance_f64 variance;
    rm_buffer_complex_f64 scratch;
} rm_analyticsignaluargs;
typedef struct {
    rm_view_f64 x;
    double rate;
    double half_bandwidth;
    size_t taper_count;
    rm_buffer_f64 power;
    rm_buffer_f64 scratch;
} rm_multitaperargs;
typedef struct {
    rm_view_f64 x;
    double rate;
    double half_bandwidth;
    size_t taper_count;
    rm_buffer_f64 power;
    rm_buffer_f64 scratch;
} rm_multitaperadaptiveargs;
typedef struct {
    rm_view_f64 x;
    double rate;
    double half_bandwidth;
    size_t taper_count;
    rm_buffer_f64 f;
    rm_buffer_f64 scratch;
} rm_multitaperftestargs;
typedef struct {
    rm_view_f64 x;
    rm_view_f64 std_dev;
    double rate;
    double half_bandwidth;
    size_t taper_count;
    uint32_t weighting;
    rm_buffer_f64 power;
    rm_buffer_f64 uncertainty_std_dev;
    rm_buffer_f64 bias;
    rm_buffer_f64 degrees_of_freedom;
    rm_buffer_f64 scratch;
} rm_multitaperuargs;
typedef struct {
    rm_view_f64 t;
    rm_view_f64 y;
    rm_view_f64 std_dev;
    rm_view_f64 frequencies;
    size_t terms;
    uint32_t fit_mean;
    rm_buffer_f64 power;
} rm_lombscargleargs;
typedef struct {
    size_t count;
    size_t terms;
    uint32_t fit_mean;
    rm_buffer_usize result;
} rm_fastscratchlenargs;
typedef struct {
    rm_view_f64 t;
    rm_view_f64 y;
    rm_view_f64 std_dev;
    rm_view_f64 frequencies;
    size_t terms;
    uint32_t fit_mean;
    rm_buffer_f64 power;
    rm_buffer_f64 scratch;
} rm_lombscarglefastargs;
typedef struct {
    rm_view_f64 t;
    rm_view_f64 y;
    rm_view_f64 std_dev;
    rm_view_f64 frequencies;
    size_t terms;
    uint32_t fit_mean;
    rm_buffer_f64 power;
    rm_buffer_f64 uncertainty_std_dev;
    rm_buffer_f64 bias;
} rm_lombscargleuargs;
typedef struct {
    double power;
    size_t samples;
    size_t terms;
    uint32_t fit_mean;
    rm_buffer_f64 result;
} rm_falsealarmprobabilityargs;
typedef struct {
    rm_view_complex_f64 x;
    rm_buffer_complex_f64 work;
    rm_buffer_f64 result;
} rm_tonefrequencyargs;
typedef struct {
    rm_view_complex_f64 x;
    rm_view_complex_f64 std_dev;
    rm_buffer_complex_f64 work;
    rm_buffer_toneresult_f64 result;
} rm_tonefrequencyuargs;
typedef struct {
    rm_view_complex_f64 x;
    size_t count;
    rm_buffer_f64 out;
    rm_buffer_complex_f64 work;
} rm_naffargs;
typedef struct {
    double rate;
    size_t overlap;
    uint32_t detrend;
    uint32_t scaling;
    rm_view_f64 window;
    rm_view_f64 x;
    rm_buffer_f64 archive;
    rm_buffer_usize used;
    rm_buffer_usize result;
    rm_buffer_f64 power;
    rm_buffer_f64 scratch;
} rm_welchstreamargs;
typedef struct {
    rm_view_f64 x;
    double rate;
    rm_view_f64 window;
    uint32_t detrend;
    uint32_t scaling;
    rm_buffer_f64 out;
    rm_buffer_f64 scratch;
} rm_periodogramargs;
typedef struct {
    rm_view_f64 x;
    rm_view_f64 y;
    double rate;
    rm_view_f64 window;
    size_t overlap;
    uint32_t detrend;
    uint32_t scaling;
    rm_buffer_complex_f64 out;
    rm_buffer_f64 scratch;
    rm_buffer_usize result;
} rm_crossargs;
typedef struct {
    rm_view_f64 x;
    rm_view_f64 y;
    double rate;
    rm_view_f64 window;
    size_t overlap;
    uint32_t detrend;
    uint32_t scaling;
    rm_buffer_f64 out;
    rm_buffer_f64 scratch;
    rm_buffer_usize result;
} rm_coherenceargs;
typedef struct {
    size_t n;
    rm_buffer_usize result;
} rm_crossscratchlenargs;
typedef struct {
    uint32_t window;
    uint32_t symmetry;
    rm_buffer_f32 out;
} rm_cosinewindowargsf32;
typedef struct {
    rm_complex_f32 value;
    rm_complexvariance_f32 variance;
    rm_buffer_polar_f32 result;
} rm_polarargsf32;
typedef struct {
    float beta;
    rm_buffer_f32 out;
} rm_kaiserargsf32;
typedef struct {
    rm_view_f32 window;
    rm_buffer_f32 result;
} rm_coherentgainargsf32;
typedef struct {
    rm_view_f32 window;
    rm_buffer_f32 result;
} rm_noisebandwidthargsf32;
typedef struct {
    float half_bandwidth;
    size_t count;
    rm_buffer_f32 out;
    rm_buffer_f32 ratios;
    rm_buffer_f64 work;
} rm_dpssargsf32;
typedef struct {
    rm_view_f32 x;
    float rate;
    rm_view_f32 window;
    size_t overlap;
    uint32_t detrend;
    uint32_t scaling;
    rm_buffer_f32 power;
    rm_buffer_f32 scratch;
} rm_welchargsf32;
typedef struct {
    rm_view_f32 x;
    rm_view_f32 std_dev;
    float rate;
    rm_view_f32 window;
    size_t overlap;
    uint32_t detrend;
    uint32_t scaling;
    rm_buffer_f32 power;
    rm_buffer_f32 uncertainty_std_dev;
    rm_buffer_f32 bias;
    rm_buffer_f32 degrees_of_freedom;
    rm_buffer_f32 scratch;
} rm_welchuargsf32;
typedef struct {
    rm_view_f32 x;
    rm_view_f32 window;
    size_t hop;
    rm_buffer_complex_f32 out;
    rm_buffer_complex_f32 scratch;
    rm_buffer_usize result;
} rm_stftargsf32;
typedef struct {
    rm_view_complex_f32 x;
    rm_view_f32 window;
    size_t hop;
    rm_buffer_f32 out;
    rm_buffer_complex_f32 scratch;
    rm_buffer_usize result;
} rm_istftargsf32;
typedef struct {
    rm_view_f32 x;
    rm_buffer_complex_f32 out;
    rm_buffer_complex_f32 scratch;
} rm_analyticsignalargsf32;
typedef struct {
    rm_view_f32 x;
    rm_view_f32 std_dev;
    rm_view_f32 window;
    size_t hop;
    rm_buffer_complex_f32 out;
    rm_buffer_complexvariance_f32 variance;
    rm_buffer_complex_f32 scratch;
    rm_buffer_usize result;
} rm_stftuargsf32;
typedef struct {
    rm_view_f32 x;
    rm_view_f32 std_dev;
    rm_buffer_complex_f32 out;
    rm_buffer_complexvariance_f32 variance;
    rm_buffer_complex_f32 scratch;
} rm_analyticsignaluargsf32;
typedef struct {
    rm_view_f32 x;
    float rate;
    float half_bandwidth;
    size_t taper_count;
    rm_buffer_f32 power;
    rm_buffer_f64 scratch;
} rm_multitaperargsf32;
typedef struct {
    rm_view_f32 x;
    float rate;
    float half_bandwidth;
    size_t taper_count;
    rm_buffer_f32 power;
    rm_buffer_f64 scratch;
} rm_multitaperadaptiveargsf32;
typedef struct {
    rm_view_f32 x;
    float rate;
    float half_bandwidth;
    size_t taper_count;
    rm_buffer_f32 f;
    rm_buffer_f64 scratch;
} rm_multitaperftestargsf32;
typedef struct {
    rm_view_f32 x;
    rm_view_f32 std_dev;
    float rate;
    float half_bandwidth;
    size_t taper_count;
    uint32_t weighting;
    rm_buffer_f32 power;
    rm_buffer_f32 uncertainty_std_dev;
    rm_buffer_f32 bias;
    rm_buffer_f32 degrees_of_freedom;
    rm_buffer_f64 scratch;
} rm_multitaperuargsf32;
typedef struct {
    rm_view_f32 t;
    rm_view_f32 y;
    rm_view_f32 std_dev;
    rm_view_f32 frequencies;
    size_t terms;
    uint32_t fit_mean;
    rm_buffer_f32 power;
} rm_lombscargleargsf32;
typedef struct {
    size_t count;
    size_t terms;
    uint32_t fit_mean;
    rm_buffer_usize result;
} rm_fastscratchlenargsf32;
typedef struct {
    rm_view_f32 t;
    rm_view_f32 y;
    rm_view_f32 std_dev;
    rm_view_f32 frequencies;
    size_t terms;
    uint32_t fit_mean;
    rm_buffer_f32 power;
    rm_buffer_f64 scratch;
} rm_lombscarglefastargsf32;
typedef struct {
    rm_view_f32 t;
    rm_view_f32 y;
    rm_view_f32 std_dev;
    rm_view_f32 frequencies;
    size_t terms;
    uint32_t fit_mean;
    rm_buffer_f32 power;
    rm_buffer_f32 uncertainty_std_dev;
    rm_buffer_f32 bias;
} rm_lombscargleuargsf32;
typedef struct {
    float power;
    size_t samples;
    size_t terms;
    uint32_t fit_mean;
    rm_buffer_f32 result;
} rm_falsealarmprobabilityargsf32;
typedef struct {
    rm_view_complex_f32 x;
    rm_buffer_complex_f32 work;
    rm_buffer_f32 result;
} rm_tonefrequencyargsf32;
typedef struct {
    rm_view_complex_f32 x;
    rm_view_complex_f32 std_dev;
    rm_buffer_complex_f32 work;
    rm_buffer_toneresult_f32 result;
} rm_tonefrequencyuargsf32;
typedef struct {
    rm_view_complex_f32 x;
    size_t count;
    rm_buffer_f32 out;
    rm_buffer_complex_f32 work;
} rm_naffargsf32;
typedef struct {
    float rate;
    size_t overlap;
    uint32_t detrend;
    uint32_t scaling;
    rm_view_f32 window;
    rm_view_f32 x;
    rm_buffer_f32 archive;
    rm_buffer_usize used;
    rm_buffer_usize result;
    rm_buffer_f32 power;
    rm_buffer_f32 scratch;
} rm_welchstreamargsf32;
typedef struct {
    rm_view_f32 x;
    float rate;
    rm_view_f32 window;
    uint32_t detrend;
    uint32_t scaling;
    rm_buffer_f32 out;
    rm_buffer_f32 scratch;
} rm_periodogramargsf32;
typedef struct {
    rm_view_f32 x;
    rm_view_f32 y;
    float rate;
    rm_view_f32 window;
    size_t overlap;
    uint32_t detrend;
    uint32_t scaling;
    rm_buffer_complex_f32 out;
    rm_buffer_f32 scratch;
    rm_buffer_usize result;
} rm_crossargsf32;
typedef struct {
    rm_view_f32 x;
    rm_view_f32 y;
    float rate;
    rm_view_f32 window;
    size_t overlap;
    uint32_t detrend;
    uint32_t scaling;
    rm_buffer_f32 out;
    rm_buffer_f32 scratch;
    rm_buffer_usize result;
} rm_coherenceargsf32;
typedef struct {
    size_t n;
    rm_buffer_usize result;
} rm_crossscratchlenargsf32;
typedef struct {
    rm_view_f64 y;
    rm_view_f64 std_dev;
    rm_buffer_f64 out;
} rm_excessvarianceargs;
typedef struct {
    rm_view_f64 t;
    rm_view_f64 y;
    rm_view_f64 std_dev;
    rm_view_f64 lag_edges;
    uint32_t estimator;
    rm_buffer_f64 squared;
    rm_buffer_u64 pairs;
    rm_buffer_f64 work;
} rm_structurefunctionargs;
typedef struct {
    rm_view_f64 t_a;
    rm_view_f64 a;
    rm_view_f64 t_b;
    rm_view_f64 b;
    rm_view_f64 lags;
    uint32_t mode;
    size_t min_pairs;
    rm_buffer_f64 correlation;
    rm_buffer_usize pairs;
} rm_interpolatedcorrelationargs;
typedef struct {
    rm_view_f64 t_a;
    rm_view_f64 a;
    rm_view_f64 std_dev_a;
    rm_view_f64 t_b;
    rm_view_f64 b;
    rm_view_f64 std_dev_b;
    rm_view_f64 lag_edges;
    rm_buffer_f64 correlation;
    rm_buffer_f64 std_err;
    rm_buffer_u64 pairs;
    rm_buffer_f64 work;
} rm_discretecorrelationargs;
typedef struct {
    double r;
    size_t pairs;
    rm_buffer_f64 out;
} rm_correlationintervalargs;
typedef struct {
    double x;
    double std_dev;
    double tau;
    rm_buffer_f64 out;
} rm_drwmodelargs;
typedef struct {
    double x;
    double std_dev;
    double tau;
    double std_dev_u;
    double tau_u;
    rm_buffer_f64 out;
} rm_drwmodeluargs;
typedef struct {
    double frequency;
    double amplitude;
    double knee_frequency;
    double slope_low;
    double slope_high;
    rm_buffer_f64 out;
} rm_powerlawargs;
typedef struct {
    double amplitude;
    double tau;
    rm_buffer_f64 out;
} rm_drwwalkargs;
typedef struct {
    rm_view_f64 t;
    rm_view_f64 y;
    rm_view_f64 std_dev;
    double mean;
    double walk_std_dev;
    double tau;
    rm_buffer_f64 out;
} rm_drwlikelihoodargs;
typedef struct {
    rm_view_f64 t;
    rm_view_f64 y;
    rm_view_f64 std_dev;
    double walk_std_dev;
    double tau;
    rm_buffer_f64 out;
} rm_drwfitmeanargs;
typedef struct {
    rm_view_f64 t;
    rm_view_f64 std_dev;
    double mean;
    double walk_std_dev;
    double tau;
    uint64_t seed;
    rm_buffer_f64 out;
} rm_drwsimulateargs;
typedef struct {
    rm_view_f32 y;
    rm_view_f32 std_dev;
    rm_buffer_f32 out;
} rm_excessvarianceargsf32;
typedef struct {
    rm_view_f32 t;
    rm_view_f32 y;
    rm_view_f32 std_dev;
    rm_view_f32 lag_edges;
    uint32_t estimator;
    rm_buffer_f32 squared;
    rm_buffer_u64 pairs;
    rm_buffer_f64 work;
} rm_structurefunctionargsf32;
typedef struct {
    rm_view_f32 t_a;
    rm_view_f32 a;
    rm_view_f32 t_b;
    rm_view_f32 b;
    rm_view_f32 lags;
    uint32_t mode;
    size_t min_pairs;
    rm_buffer_f32 correlation;
    rm_buffer_usize pairs;
} rm_interpolatedcorrelationargsf32;
typedef struct {
    rm_view_f32 t_a;
    rm_view_f32 a;
    rm_view_f32 std_dev_a;
    rm_view_f32 t_b;
    rm_view_f32 b;
    rm_view_f32 std_dev_b;
    rm_view_f32 lag_edges;
    rm_buffer_f32 correlation;
    rm_buffer_f32 std_err;
    rm_buffer_u64 pairs;
    rm_buffer_f64 work;
} rm_discretecorrelationargsf32;
typedef struct {
    float r;
    size_t pairs;
    rm_buffer_f32 out;
} rm_correlationintervalargsf32;
typedef struct {
    float x;
    float std_dev;
    float tau;
    rm_buffer_f32 out;
} rm_drwmodelargsf32;
typedef struct {
    float x;
    float std_dev;
    float tau;
    float std_dev_u;
    float tau_u;
    rm_buffer_f32 out;
} rm_drwmodeluargsf32;
typedef struct {
    float frequency;
    float amplitude;
    float knee_frequency;
    float slope_low;
    float slope_high;
    rm_buffer_f32 out;
} rm_powerlawargsf32;
typedef struct {
    float amplitude;
    float tau;
    rm_buffer_f32 out;
} rm_drwwalkargsf32;
typedef struct {
    rm_view_f32 t;
    rm_view_f32 y;
    rm_view_f32 std_dev;
    float mean;
    float walk_std_dev;
    float tau;
    rm_buffer_f32 out;
} rm_drwlikelihoodargsf32;
typedef struct {
    rm_view_f32 t;
    rm_view_f32 y;
    rm_view_f32 std_dev;
    float walk_std_dev;
    float tau;
    rm_buffer_f32 out;
} rm_drwfitmeanargsf32;
typedef struct {
    rm_view_f32 t;
    rm_view_f32 std_dev;
    float mean;
    float walk_std_dev;
    float tau;
    uint64_t seed;
    rm_buffer_f32 out;
} rm_drwsimulateargsf32;
typedef struct {
    rm_ratio beta;
    rm_buffer_f64 out;
} rm_kaiserargsratio;
typedef struct {
    int64_t beta;
    rm_buffer_f64 out;
} rm_kaiserargsi64;
typedef struct {
    rm_ratio half_bandwidth;
    size_t count;
    rm_buffer_f64 out;
    rm_buffer_f64 ratios;
    rm_buffer_f64 work;
} rm_dpssargsratio;
typedef struct {
    int64_t half_bandwidth;
    size_t count;
    rm_buffer_f64 out;
    rm_buffer_f64 ratios;
    rm_buffer_f64 work;
} rm_dpssargsi64;
typedef struct {
    rm_ratio power;
    size_t samples;
    size_t terms;
    uint32_t fit_mean;
    rm_buffer_f64 result;
} rm_falsealarmprobabilityargsratio;
typedef struct {
    int64_t power;
    size_t samples;
    size_t terms;
    uint32_t fit_mean;
    rm_buffer_f64 result;
} rm_falsealarmprobabilityargsi64;
typedef struct {
    rm_ratio r;
    size_t pairs;
    rm_buffer_f64 out;
} rm_correlationintervalargsratio;
typedef struct {
    int64_t r;
    size_t pairs;
    rm_buffer_f64 out;
} rm_correlationintervalargsi64;
typedef struct {
    rm_ratio x;
    rm_ratio std_dev;
    rm_ratio tau;
    rm_buffer_f64 out;
} rm_drwcovarianceargsratio;
typedef struct {
    int64_t x;
    int64_t std_dev;
    int64_t tau;
    rm_buffer_f64 out;
} rm_drwcovarianceargsi64;
typedef struct {
    rm_ratio x;
    rm_ratio std_dev;
    rm_ratio tau;
    rm_buffer_f64 out;
} rm_drwstructurefunctionargsratio;
typedef struct {
    int64_t x;
    int64_t std_dev;
    int64_t tau;
    rm_buffer_f64 out;
} rm_drwstructurefunctionargsi64;
typedef struct {
    rm_ratio x;
    rm_ratio std_dev;
    rm_ratio tau;
    rm_buffer_f64 out;
} rm_drwpowerargsratio;
typedef struct {
    int64_t x;
    int64_t std_dev;
    int64_t tau;
    rm_buffer_f64 out;
} rm_drwpowerargsi64;
typedef struct {
    rm_ratio frequency;
    rm_ratio amplitude;
    rm_ratio knee_frequency;
    rm_ratio slope_low;
    rm_ratio slope_high;
    rm_buffer_f64 out;
} rm_bendingpowerlawargsratio;
typedef struct {
    int64_t frequency;
    int64_t amplitude;
    int64_t knee_frequency;
    int64_t slope_low;
    int64_t slope_high;
    rm_buffer_f64 out;
} rm_bendingpowerlawargsi64;
typedef struct {
    rm_ratio frequency;
    rm_ratio amplitude;
    rm_ratio knee_frequency;
    rm_ratio slope_low;
    rm_ratio slope_high;
    rm_buffer_f64 out;
} rm_brokenpowerlawargsratio;
typedef struct {
    int64_t frequency;
    int64_t amplitude;
    int64_t knee_frequency;
    int64_t slope_low;
    int64_t slope_high;
    rm_buffer_f64 out;
} rm_brokenpowerlawargsi64;
int32_t rm_spectralest_cosine_window(rm_cosinewindowargs a, rm_detail *detail);
int32_t rm_spectralest_polar(rm_polarargs a, rm_detail *detail);
int32_t rm_spectralest_kaiser(rm_kaiserargs a, rm_detail *detail);
int32_t rm_spectralest_coherent_gain(rm_coherentgainargs a, rm_detail *detail);
int32_t rm_spectralest_noise_bandwidth(rm_noisebandwidthargs a, rm_detail *detail);
int32_t rm_spectralest_dpss(rm_dpssargs a, rm_detail *detail);
int32_t rm_spectralest_welch(rm_welchargs a, rm_detail *detail);
int32_t rm_spectralest_welch_u(rm_welchuargs a, rm_detail *detail);
int32_t rm_spectralest_stft(rm_stftargs a, rm_detail *detail);
int32_t rm_spectralest_istft(rm_istftargs a, rm_detail *detail);
int32_t rm_spectralest_analytic_signal(rm_analyticsignalargs a, rm_detail *detail);
int32_t rm_spectralest_stft_u(rm_stftuargs a, rm_detail *detail);
int32_t rm_spectralest_analytic_signal_u(rm_analyticsignaluargs a, rm_detail *detail);
int32_t rm_spectralest_multitaper(rm_multitaperargs a, rm_detail *detail);
int32_t rm_spectralest_multitaper_adaptive(rm_multitaperadaptiveargs a, rm_detail *detail);
int32_t rm_spectralest_multitaper_f_test(rm_multitaperftestargs a, rm_detail *detail);
int32_t rm_spectralest_multitaper_u(rm_multitaperuargs a, rm_detail *detail);
int32_t rm_spectralest_lomb_scargle(rm_lombscargleargs a, rm_detail *detail);
int32_t rm_spectralest_fast_scratch_len(rm_fastscratchlenargs a, rm_detail *detail);
int32_t rm_spectralest_lomb_scargle_fast(rm_lombscarglefastargs a, rm_detail *detail);
int32_t rm_spectralest_lomb_scargle_u(rm_lombscargleuargs a, rm_detail *detail);
int32_t rm_spectralest_false_alarm_probability(rm_falsealarmprobabilityargs a, rm_detail *detail);
int32_t rm_spectralest_tone_frequency(rm_tonefrequencyargs a, rm_detail *detail);
int32_t rm_spectralest_tone_frequency_u(rm_tonefrequencyuargs a, rm_detail *detail);
int32_t rm_spectralest_naff(rm_naffargs a, rm_detail *detail);
int32_t rm_spectralest_welch_new(rm_welchstreamargs a, rm_detail *detail);
int32_t rm_spectralest_welch_push(rm_welchstreamargs a, rm_detail *detail);
int32_t rm_spectralest_welch_finish(rm_welchstreamargs a, rm_detail *detail);
int32_t rm_spectralest_periodogram(rm_periodogramargs a, rm_detail *detail);
int32_t rm_spectralest_cross_spectrum(rm_crossargs a, rm_detail *detail);
int32_t rm_spectralest_transfer_h1(rm_crossargs a, rm_detail *detail);
int32_t rm_spectralest_transfer_h2(rm_crossargs a, rm_detail *detail);
int32_t rm_spectralest_coherence(rm_coherenceargs a, rm_detail *detail);
int32_t rm_spectralest_cross_spectrum_scratch_len(rm_crossscratchlenargs a, rm_detail *detail);
int32_t rm_spectralest_cosine_window_f32(rm_cosinewindowargsf32 a, rm_detail *detail);
int32_t rm_spectralest_polar_f32(rm_polarargsf32 a, rm_detail *detail);
int32_t rm_spectralest_kaiser_f32(rm_kaiserargsf32 a, rm_detail *detail);
int32_t rm_spectralest_coherent_gain_f32(rm_coherentgainargsf32 a, rm_detail *detail);
int32_t rm_spectralest_noise_bandwidth_f32(rm_noisebandwidthargsf32 a, rm_detail *detail);
int32_t rm_spectralest_dpss_f32(rm_dpssargsf32 a, rm_detail *detail);
int32_t rm_spectralest_welch_f32(rm_welchargsf32 a, rm_detail *detail);
int32_t rm_spectralest_welch_u_f32(rm_welchuargsf32 a, rm_detail *detail);
int32_t rm_spectralest_stft_f32(rm_stftargsf32 a, rm_detail *detail);
int32_t rm_spectralest_istft_f32(rm_istftargsf32 a, rm_detail *detail);
int32_t rm_spectralest_analytic_signal_f32(rm_analyticsignalargsf32 a, rm_detail *detail);
int32_t rm_spectralest_stft_u_f32(rm_stftuargsf32 a, rm_detail *detail);
int32_t rm_spectralest_analytic_signal_u_f32(rm_analyticsignaluargsf32 a, rm_detail *detail);
int32_t rm_spectralest_multitaper_f32(rm_multitaperargsf32 a, rm_detail *detail);
int32_t rm_spectralest_multitaper_adaptive_f32(rm_multitaperadaptiveargsf32 a, rm_detail *detail);
int32_t rm_spectralest_multitaper_f_test_f32(rm_multitaperftestargsf32 a, rm_detail *detail);
int32_t rm_spectralest_multitaper_u_f32(rm_multitaperuargsf32 a, rm_detail *detail);
int32_t rm_spectralest_lomb_scargle_f32(rm_lombscargleargsf32 a, rm_detail *detail);
int32_t rm_spectralest_fast_scratch_len_f32(rm_fastscratchlenargsf32 a, rm_detail *detail);
int32_t rm_spectralest_lomb_scargle_fast_f32(rm_lombscarglefastargsf32 a, rm_detail *detail);
int32_t rm_spectralest_lomb_scargle_u_f32(rm_lombscargleuargsf32 a, rm_detail *detail);
int32_t rm_spectralest_false_alarm_probability_f32(rm_falsealarmprobabilityargsf32 a, rm_detail *detail);
int32_t rm_spectralest_tone_frequency_f32(rm_tonefrequencyargsf32 a, rm_detail *detail);
int32_t rm_spectralest_tone_frequency_u_f32(rm_tonefrequencyuargsf32 a, rm_detail *detail);
int32_t rm_spectralest_naff_f32(rm_naffargsf32 a, rm_detail *detail);
int32_t rm_spectralest_welch_new_f32(rm_welchstreamargsf32 a, rm_detail *detail);
int32_t rm_spectralest_welch_push_f32(rm_welchstreamargsf32 a, rm_detail *detail);
int32_t rm_spectralest_welch_finish_f32(rm_welchstreamargsf32 a, rm_detail *detail);
int32_t rm_spectralest_periodogram_f32(rm_periodogramargsf32 a, rm_detail *detail);
int32_t rm_spectralest_cross_spectrum_f32(rm_crossargsf32 a, rm_detail *detail);
int32_t rm_spectralest_transfer_h1_f32(rm_crossargsf32 a, rm_detail *detail);
int32_t rm_spectralest_transfer_h2_f32(rm_crossargsf32 a, rm_detail *detail);
int32_t rm_spectralest_coherence_f32(rm_coherenceargsf32 a, rm_detail *detail);
int32_t rm_spectralest_cross_spectrum_scratch_len_f32(rm_crossscratchlenargsf32 a, rm_detail *detail);
int32_t rm_spectralest_excess_variance(rm_excessvarianceargs a, rm_detail *detail);
int32_t rm_spectralest_structure_function(rm_structurefunctionargs a, rm_detail *detail);
int32_t rm_spectralest_interpolated_cross_correlation(rm_interpolatedcorrelationargs a, rm_detail *detail);
int32_t rm_spectralest_discrete_correlation(rm_discretecorrelationargs a, rm_detail *detail);
int32_t rm_spectralest_correlation_interval(rm_correlationintervalargs a, rm_detail *detail);
int32_t rm_spectralest_drw_covariance(rm_drwmodelargs a, rm_detail *detail);
int32_t rm_spectralest_drw_structure_function(rm_drwmodelargs a, rm_detail *detail);
int32_t rm_spectralest_drw_power(rm_drwmodelargs a, rm_detail *detail);
int32_t rm_spectralest_drw_covariance_u(rm_drwmodeluargs a, rm_detail *detail);
int32_t rm_spectralest_drw_structure_function_u(rm_drwmodeluargs a, rm_detail *detail);
int32_t rm_spectralest_drw_power_u(rm_drwmodeluargs a, rm_detail *detail);
int32_t rm_spectralest_bending_power_law(rm_powerlawargs a, rm_detail *detail);
int32_t rm_spectralest_broken_power_law(rm_powerlawargs a, rm_detail *detail);
int32_t rm_spectralest_drw_from_driving_amplitude(rm_drwwalkargs a, rm_detail *detail);
int32_t rm_spectralest_drw_from_sf_infinity(rm_drwwalkargs a, rm_detail *detail);
int32_t rm_spectralest_drw_log_likelihood(rm_drwlikelihoodargs a, rm_detail *detail);
int32_t rm_spectralest_drw_fit_mean(rm_drwfitmeanargs a, rm_detail *detail);
int32_t rm_spectralest_drw_simulate(rm_drwsimulateargs a, rm_detail *detail);
int32_t rm_spectralest_excess_variance_f32(rm_excessvarianceargsf32 a, rm_detail *detail);
int32_t rm_spectralest_structure_function_f32(rm_structurefunctionargsf32 a, rm_detail *detail);
int32_t rm_spectralest_interpolated_cross_correlation_f32(rm_interpolatedcorrelationargsf32 a, rm_detail *detail);
int32_t rm_spectralest_discrete_correlation_f32(rm_discretecorrelationargsf32 a, rm_detail *detail);
int32_t rm_spectralest_correlation_interval_f32(rm_correlationintervalargsf32 a, rm_detail *detail);
int32_t rm_spectralest_drw_covariance_f32(rm_drwmodelargsf32 a, rm_detail *detail);
int32_t rm_spectralest_drw_structure_function_f32(rm_drwmodelargsf32 a, rm_detail *detail);
int32_t rm_spectralest_drw_power_f32(rm_drwmodelargsf32 a, rm_detail *detail);
int32_t rm_spectralest_drw_covariance_u_f32(rm_drwmodeluargsf32 a, rm_detail *detail);
int32_t rm_spectralest_drw_structure_function_u_f32(rm_drwmodeluargsf32 a, rm_detail *detail);
int32_t rm_spectralest_drw_power_u_f32(rm_drwmodeluargsf32 a, rm_detail *detail);
int32_t rm_spectralest_bending_power_law_f32(rm_powerlawargsf32 a, rm_detail *detail);
int32_t rm_spectralest_broken_power_law_f32(rm_powerlawargsf32 a, rm_detail *detail);
int32_t rm_spectralest_drw_from_driving_amplitude_f32(rm_drwwalkargsf32 a, rm_detail *detail);
int32_t rm_spectralest_drw_from_sf_infinity_f32(rm_drwwalkargsf32 a, rm_detail *detail);
int32_t rm_spectralest_drw_log_likelihood_f32(rm_drwlikelihoodargsf32 a, rm_detail *detail);
int32_t rm_spectralest_drw_fit_mean_f32(rm_drwfitmeanargsf32 a, rm_detail *detail);
int32_t rm_spectralest_drw_simulate_f32(rm_drwsimulateargsf32 a, rm_detail *detail);
int32_t rm_spectralest_kaiser_ratio(rm_kaiserargsratio a, rm_detail *detail);
int32_t rm_spectralest_kaiser_i64(rm_kaiserargsi64 a, rm_detail *detail);
int32_t rm_spectralest_dpss_ratio(rm_dpssargsratio a, rm_detail *detail);
int32_t rm_spectralest_dpss_i64(rm_dpssargsi64 a, rm_detail *detail);
int32_t rm_spectralest_false_alarm_probability_ratio(rm_falsealarmprobabilityargsratio a, rm_detail *detail);
int32_t rm_spectralest_false_alarm_probability_i64(rm_falsealarmprobabilityargsi64 a, rm_detail *detail);
int32_t rm_spectralest_correlation_interval_ratio(rm_correlationintervalargsratio a, rm_detail *detail);
int32_t rm_spectralest_correlation_interval_i64(rm_correlationintervalargsi64 a, rm_detail *detail);
int32_t rm_spectralest_drw_covariance_ratio(rm_drwcovarianceargsratio a, rm_detail *detail);
int32_t rm_spectralest_drw_covariance_i64(rm_drwcovarianceargsi64 a, rm_detail *detail);
int32_t rm_spectralest_drw_structure_function_ratio(rm_drwstructurefunctionargsratio a, rm_detail *detail);
int32_t rm_spectralest_drw_structure_function_i64(rm_drwstructurefunctionargsi64 a, rm_detail *detail);
int32_t rm_spectralest_drw_power_ratio(rm_drwpowerargsratio a, rm_detail *detail);
int32_t rm_spectralest_drw_power_i64(rm_drwpowerargsi64 a, rm_detail *detail);
int32_t rm_spectralest_bending_power_law_ratio(rm_bendingpowerlawargsratio a, rm_detail *detail);
int32_t rm_spectralest_bending_power_law_i64(rm_bendingpowerlawargsi64 a, rm_detail *detail);
int32_t rm_spectralest_broken_power_law_ratio(rm_brokenpowerlawargsratio a, rm_detail *detail);
int32_t rm_spectralest_broken_power_law_i64(rm_brokenpowerlawargsi64 a, rm_detail *detail);
