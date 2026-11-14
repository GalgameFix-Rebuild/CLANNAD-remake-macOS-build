#!/usr/bin/env python3
"""Correlate the two isolated native BGM range probes with original BGM01 PCM.

Use global python3 with numpy. Reads recordings, manifests and reference audio;
writes only the JSON result. No audio editing, playback, time warping or engine
execution. A failed/interrupted capture produces a failed result, not a pass.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import sys
import wave

import numpy as np


BASE = Path(__file__).resolve().parents[1]
DEFAULT_RUNS = BASE / 'reference/verification/harness-v1/runs'
MIN_TEMPLATE_NCC = 0.985
MIN_ROLLING_NCC = 0.990
MAX_TIME_ERROR_SECONDS = 0.002
TAIL_GUARD_SECONDS = 0.200
PROBE_PLAY_SECONDS = 6.500
QUIET_RMS = 1e-4


def digest(path: Path) -> str:
    h = hashlib.sha256()
    with path.open('rb') as f:
        for block in iter(lambda: f.read(1024 * 1024), b''):
            h.update(block)
    return h.hexdigest()


def relative(path: Path) -> str:
    try:
        return str(path.resolve().relative_to(BASE))
    except ValueError:
        return str(path.resolve())


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def pcm(path: Path, limit_frames: int | None = None) -> tuple[dict, np.ndarray]:
    with wave.open(str(path), 'rb') as w:
        info = {'sample_rate_hz': w.getframerate(), 'channels': w.getnchannels(),
                'bits': w.getsampwidth() * 8, 'frame_count': w.getnframes()}
        require(info['bits'] == 16 and info['channels'] == 2 and w.getcomptype() == 'NONE',
                f'Expected stereo signed-16 PCM WAV: {path}')
        requested = min(w.getnframes(), limit_frames) if limit_frames else w.getnframes()
        raw = w.readframes(requested)
        require(len(raw) == requested * 4, f'Unfinished/truncated WAV: {path}')
    samples = np.frombuffer(raw, dtype='<i2').reshape(-1, 2).astype(np.float64) / 32768.0
    info['duration_seconds'] = info['frame_count'] / info['sample_rate_hz']
    return info, samples


class NCCMatcher:
    """FFT sliding zero-mean NCC with a real energy gate for startup silence."""
    def __init__(self, capture: np.ndarray, rate: int):
        self.y = capture.mean(axis=1)
        self.rate = rate
        self.cache = {}

    def score(self, template: np.ndarray) -> np.ndarray:
        t = template.mean(axis=1).copy() if template.ndim == 2 else template.copy()
        t -= t.mean()
        m, n = len(t), len(self.y)
        require(m <= n and float(np.dot(t, t)) > 1e-10, 'Empty/quiet correlation template')
        if m not in self.cache:
            size = 1 << (n + m - 2).bit_length()
            sums = np.r_[0.0, np.cumsum(self.y)]
            sums2 = np.r_[0.0, np.cumsum(self.y * self.y)]
            var = np.maximum(sums2[m:] - sums2[:-m] -
                             (sums[m:] - sums[:-m]) ** 2 / m, 0.0)
            self.cache[m] = (size, np.fft.rfft(self.y, size), var)
        size, yf, var = self.cache[m]
        cov = np.fft.irfft(yf * np.fft.rfft(t[::-1], size), size)[m - 1:n]
        out = np.full_like(cov, -np.inf)
        # FFT roundoff divided by near-zero energy can otherwise create NCC>1
        # in exact startup silence. Those windows are not candidate matches.
        useful = var / m > 1e-9
        out[useful] = cov[useful] / np.sqrt(var[useful] * np.dot(t, t))
        require(not np.any(out[useful] > 1.00001), 'Invalid NCC normalization')
        out[useful] = np.clip(out[useful], -1.0, 1.0)
        return out

    def best(self, scores: np.ndarray, expected: int | None = None) -> dict:
        lo, hi = 0, len(scores)
        if expected is not None:
            radius = round(self.rate * 0.020)
            lo, hi = max(0, expected - radius), min(len(scores), expected + radius + 1)
        require(lo < hi, 'Expected window falls outside capture')
        i = lo + int(np.argmax(scores[lo:hi]))
        value = float(scores[i])
        return {'capture_frame': i, 'capture_seconds': i / self.rate,
                'ncc': value if np.isfinite(value) else None}

    def peaks(self, scores: np.ndarray) -> list[dict]:
        work = scores.copy()
        peaks = []
        for _ in range(64):
            best = self.best(work)
            if best['ncc'] is None or best['ncc'] < MIN_TEMPLATE_NCC:
                break
            peaks.append(best)
            i = best['capture_frame']
            r = round(self.rate * .200)
            work[max(0, i - r):i + r + 1] = -np.inf
        return sorted(peaks, key=lambda x: x['capture_frame'])


def model_pcm(source: np.ndarray, raw_start: int, raw_end: int, raw_loop: int,
              count: int) -> np.ndarray:
    t = np.arange(count, dtype=np.int64)
    initial = raw_end - raw_start
    index = np.where(t < initial, raw_start + t,
                     raw_loop + (t - initial) % (raw_end - raw_loop))
    return source[index]


def rolling_checks(expected: np.ndarray, actual: np.ndarray, rate: int) -> dict:
    require(expected.shape == actual.shape, 'Model/capture window lengths differ')
    width, stride = round(.100 * rate), round(.050 * rate)
    rows = []
    # Preserve both channels and mono: a mixed mono waveform alone could hide
    # a failed channel. Every informative interior window is retained.
    for offset in range(0, len(expected) - width + 1, stride):
        a, b = expected[offset:offset + width], actual[offset:offset + width]
        labels = [('left', a[:, 0], b[:, 0]), ('right', a[:, 1], b[:, 1]),
                  ('mono', a.mean(axis=1), b.mean(axis=1))]
        for label, x, y in labels:
            x, y = x - x.mean(), y - y.mean()
            xx, yy = float(np.dot(x, x)), float(np.dot(y, y))
            xr, yr = np.sqrt(xx / width), np.sqrt(yy / width)
            if xr < QUIET_RMS:
                row = {'kind': 'expected_quiet', 'passed': bool(yr < QUIET_RMS),
                       'ncc': None, 'gain': None}
            else:
                cov = float(np.dot(x, y))
                co = cov / np.sqrt(xx * yy) if yy > 1e-30 else 0.0
                row = {'kind': 'signal', 'passed': bool(co >= MIN_ROLLING_NCC),
                       'ncc': co, 'gain': cov / xx}
            rows.append({'elapsed_seconds': offset / rate, 'channel': label,
                         'source_rms': float(xr), 'capture_rms': float(yr), **row})
    signal = [r for r in rows if r['ncc'] is not None]
    gains = [r['gain'] for r in signal]
    median_gain = float(np.median(gains)) if gains else None
    gain_stable = bool(median_gain and median_gain > 0 and
                       all(.90 <= g / median_gain <= 1.10 for g in gains))
    failed = [r for r in rows if not r['passed']]
    return {'passed': bool(signal and not failed and gain_stable),
            'window_seconds': .100, 'stride_seconds': .050,
            'minimum_ncc': min((r['ncc'] for r in signal), default=None),
            'median_gain': median_gain, 'minimum_gain': min(gains, default=None),
            'maximum_gain': max(gains, default=None), 'gain_stable_within_10_percent': gain_stable,
            'window_channel_checks': len(rows), 'failed_window_channel_checks': len(failed),
            'windows': rows}


def check_provenance(run: Path, track: dict, engine_hash: str) -> tuple[dict, dict, dict]:
    manifest_path, result_path = run / 'manifest.json', run / 'result.json'
    manifest = json.loads(manifest_path.read_text())
    result = json.loads(result_path.read_text())
    require(result.get('status') == 'complete_marker_observed', 'Native probe did not finish')
    require(manifest.get('evidence_mode') == 'H' and manifest.get('audio_requested') is True,
            'Not a recorded H audio probe')
    require(manifest.get('original_inputs_unchanged') is True and
            manifest['original_hashes_before'] == manifest['original_hashes_after'],
            'Original-file preservation check missing/failed')
    checked_inputs = {}
    for name, expected_hash in manifest['inputs'].items():
        p = run / name
        require(p.is_file() and digest(p) == expected_hash, f'Input hash mismatch: {p}')
        checked_inputs[name] = expected_hash
    require(checked_inputs.get('game/SiglusEngine_Steam.exe') == engine_hash,
            'Runtime engine is different from the statically audited engine')
    nwa = run / 'game/bgm/BGM01.nwa'
    require(nwa.is_file() and digest(nwa) == track['nwa']['sha256'], 'Runtime NWA differs from original BGM01')
    marker = manifest['complete_marker']
    require(result[marker['bank']][marker['index']] == marker['value'], 'Complete marker differs')
    config = (run / 'source/Gameexe.ini').read_text(encoding='utf-8-sig')
    matches = re.findall(r'^#BGM\.000\s*=\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*'
                         r'(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*$', config, re.M)
    require(len(matches) == 1, 'Cannot identify unique BGM000 configuration')
    logical, resource, *numbers = matches[0]
    raw = tuple(int(x, 10) for x in numbers)
    require(logical == resource == 'BGM01' and raw in ((0, 88200, 44100), (22050, 88200, 44100)),
            f'Unexpected range variant: {matches[0]}')
    probe = (run / 'source/probe.ss').read_text(encoding='utf-8-sig')
    require(re.findall(r'bgm\.play\(\s*"([^"]+)"\s*\)', probe) == ['BGM01'] and
            'start_pos' not in probe, 'Probe play call is not the expected default-start call')
    require(probe.count('bgm.stop(0)') == 1, 'Expected one explicit stop for the tail-boundary guard')
    tail = probe.split('bgm.play("BGM01")', 1)[1].split('bgm.stop(0)', 1)[0]
    waits = re.findall(r'timewait\(\s*(\d+)\s*\)', tail)
    require(sum(int(x) for x in waits) == 6500, 'Unexpected playback duration in probe')
    require('syscom.set_bgmfade_onoff(0)' in probe, 'Probe ducking setting not fixed')
    return ({'run_path': relative(run), 'fixture_id': manifest['fixture_id'],
             'started_utc': manifest['started_utc'], 'evidence_mode': 'H',
             'wine_version': manifest['wine_version'], 'engine_profile': manifest['engine_profile'],
             'compiler_const_profile': manifest['compiler_const_profile'],
             'manifest_sha256': digest(manifest_path), 'result_sha256': digest(result_path),
             'verified_input_hashes': checked_inputs, 'runtime_nwa_sha256': track['nwa']['sha256'],
             'original_inputs_unchanged': True,
             'complete_marker': marker, 'native_get_play_pos_frames': result['Z'][1800:1803]},
            {'start_frame': raw[0], 'end_frame_exclusive': raw[1], 'loop_restart_frame': raw[2]},
            manifest)


def analyze_run(run: Path, source: np.ndarray, source_info: dict, track: dict,
                engine_hash: str) -> dict:
    provenance, config, _ = check_provenance(run, track, engine_hash)
    audio_path = run / 'audio.wav'
    original_hash = digest(audio_path)
    capture_info, capture = pcm(audio_path)
    rate = source_info['sample_rate_hz']
    require(rate == capture_info['sample_rate_hz'] == 44100, 'This verifier requires matching 44100Hz capture/source')
    require(float(np.max(np.abs(capture))) > .001, 'Capture is silent')
    start, end, loop = (config[k] for k in ('start_frame', 'end_frame_exclusive', 'loop_restart_frame'))
    m = round(.500 * rate)
    matcher = NCCMatcher(capture, rate)
    score_cache = {t: matcher.score(source[round(t * rate):round(t * rate) + m])
                   for t in (0.0, .5, 1.0, 1.5, 2.0)}
    anchor_t = start / rate
    anchor = matcher.best(score_cache[anchor_t])
    require(anchor['ncc'] is not None and anchor['ncc'] >= MIN_TEMPLATE_NCC, 'No source-intro anchor found')
    offset = anchor['capture_frame']
    checked_seconds = PROBE_PLAY_SECONDS - TAIL_GUARD_SECONDS
    count = round(checked_seconds * rate)
    require(offset + count <= len(capture), 'Capture too short for planned interior check')
    expected = model_pcm(source, start, end, loop, count)
    interior = rolling_checks(expected, capture[offset:offset + count], rate)
    initial_seconds, loop_seconds = (end - start) / rate, (end - loop) / rate
    templates = []
    expected_matches = []
    censored_tail = []
    for t, scores in score_cache.items():
        global_best = matcher.best(scores)
        templates.append({'source_start_seconds': t, 'duration_seconds': .500,
                          'global_best': global_best, 'strong_peaks': matcher.peaks(scores)})
        sf = round(t * rate)
        times = []
        if start <= sf and sf + m <= end:
            times.append((sf - start) / rate)
        if loop <= sf and sf + m <= end:
            k = 0
            while initial_seconds + k * loop_seconds + (sf - loop) / rate + .500 <= PROBE_PLAY_SECONDS + 1e-9:
                times.append(initial_seconds + k * loop_seconds + (sf - loop) / rate)
                k += 1
        for elapsed in times:
            predicted = offset + round(elapsed * rate)
            best = matcher.best(scores, predicted)
            error = (best['capture_frame'] - predicted) / rate
            if elapsed + .500 > checked_seconds + 1e-9:
                censored_tail.append({'source_start_seconds': t, 'elapsed_seconds': elapsed,
                                      'predicted_capture_frame': predicted, **best,
                                      'timing_error_seconds': error, 'status': 'not_accepted_as_pass',
                                      'reason': 'Window overlaps predefined final 0.2s stop/output-buffer guard. '
                                                'Low correlation here remains an unverified tail behavior.'})
                continue
            passed = bool(best['ncc'] is not None and best['ncc'] >= MIN_TEMPLATE_NCC and
                          abs(error) <= MAX_TIME_ERROR_SECONDS)
            expected_matches.append({'source_start_seconds': t, 'elapsed_seconds': elapsed,
                                     'predicted_capture_frame': predicted, **best,
                                     'timing_error_seconds': error, 'passed': passed})
    # Boundary templates straddle the actual end->loop jump. The capture offset
    # is fixed by the unique intro; no elastic/time-warp alignment is allowed.
    half = round(.100 * rate)
    boundary_template = np.concatenate([source[end - half:end], source[loop:loop + half]])
    boundary_scores = matcher.score(boundary_template)
    boundaries = []
    elapsed = initial_seconds
    while elapsed + .100 <= checked_seconds + 1e-9:
        predicted = offset + round(elapsed * rate) - half
        best = matcher.best(boundary_scores, predicted)
        measured = (best['capture_frame'] + half - offset) / rate
        error = measured - elapsed
        boundaries.append({'expected_elapsed_seconds': elapsed,
                           'measured_elapsed_seconds': measured,
                           'measured_capture_seconds': (best['capture_frame'] + half) / rate,
                           'ncc': best['ncc'], 'timing_error_seconds': error,
                           'passed': bool(best['ncc'] is not None and best['ncc'] >= MIN_TEMPLATE_NCC and
                                          abs(error) <= MAX_TIME_ERROR_SECONDS)})
        elapsed += loop_seconds
    periods = np.diff([b['measured_capture_seconds'] for b in boundaries])
    negative_starts = [2.0] + ([0.0] if start > 0 else [])
    negative = [{'source_start_seconds': t, 'global_best': matcher.best(score_cache[t]),
                 'passed': bool(matcher.best(score_cache[t])['ncc'] is None or
                                matcher.best(score_cache[t])['ncc'] < MIN_TEMPLATE_NCC)}
                for t in negative_starts]
    complete_loops = int(np.floor((checked_seconds - initial_seconds) / loop_seconds + 1e-9))
    checks = {'template_matches': bool(expected_matches and all(x['passed'] for x in expected_matches)),
              'boundary_matches': bool(len(boundaries) >= 4 and all(x['passed'] for x in boundaries)),
              'loop_period': bool(len(periods) >= 3 and
                                  np.max(np.abs(periods - loop_seconds)) <= MAX_TIME_ERROR_SECONDS),
              'negative_controls': all(x['passed'] for x in negative),
              'interior_waveform_no_observed_dropout': interior['passed'],
              'at_least_four_complete_post_initial_loops': complete_loops >= 4}
    audio_unchanged = digest(audio_path) == original_hash
    checks['recording_unchanged'] = audio_unchanged
    return {'provenance': provenance, 'configuration': config,
            'audio': {'path': relative(audio_path), 'sha256': original_hash, **capture_info,
                      'maximum_abs_amplitude': float(np.max(np.abs(capture)))},
            'status': 'passed_for_tested_range' if all(checks.values()) else 'failed',
            'checks': checks, 'runtime_verified_for_tested_range': all(checks.values()),
            'capture_offset': {'frames': offset, 'seconds': offset / rate,
                               'anchor_source_seconds': anchor_t, 'anchor_ncc': anchor['ncc'],
                               'meaning': 'Recording lead-in to source-start origin; includes engine startup '
                                          'and output delay, not a measurement of device latency alone.'},
            'measurement': {'sample_resolution_seconds': 1 / rate,
                            'timing_tolerance_seconds': MAX_TIME_ERROR_SECONDS,
                            'checked_playback_seconds': checked_seconds,
                            'complete_post_initial_loops_checked': complete_loops,
                            'tail_guard_seconds': TAIL_GUARD_SECONDS,
                            'tail_guard_reason': 'Intentional bgm.stop at 6.5 seconds can cut an in-flight output buffer; '
                                                 'the final 0.2s is reported as censored, not passed.',
                            'maximum_template_timing_error_seconds': max(abs(x['timing_error_seconds']) for x in expected_matches),
                            'first_loop_measured_elapsed_seconds': boundaries[0]['measured_elapsed_seconds'],
                            'loop_period_seconds': {'median': float(np.median(periods)),
                                                    'min': float(np.min(periods)), 'max': float(np.max(periods))}},
            'templates': templates, 'expected_template_matches': expected_matches,
            'censored_tail_templates': censored_tail,
            'loop_boundaries': boundaries, 'negative_controls': negative,
            'interior_waveform': interior,
            'scope': 'These two finite range/start/loop variants only; EOF sentinel, all 51 natural loops, '
                     'oneshot, stop timing, ducking and seek/save behavior remain separate.'}


def self_test() -> None:
    rng = np.random.default_rng(734921)
    rate = 1000
    source = rng.normal(0, .1, (4000, 2))
    expected = model_pcm(source, 0, 2000, 1000, 6300)
    recording = np.pad(expected * .6, ((1234, 500), (0, 0)))
    matcher = NCCMatcher(recording, rate)
    best = matcher.best(matcher.score(source[:500]))
    assert best['capture_frame'] == 1234 and best['ncc'] > .99999
    assert rolling_checks(expected, recording[1234:1234 + 6300], rate)['passed']
    damaged = recording[1234:1234 + 6300].copy()
    damaged[3000:3100] = 0
    assert not rolling_checks(expected, damaged, rate)['passed']
    wrong = model_pcm(source, 0, 1000, 500, 6300)
    assert not rolling_checks(wrong, expected, rate)['passed']
    silent = NCCMatcher(np.zeros((8000, 2)), rate).best(
        NCCMatcher(np.zeros((8000, 2)), rate).score(source[:500]))
    assert silent['ncc'] is None


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run', type=Path, action='append', help='Sealed H run; default analyzes both A/B runs')
    parser.add_argument('--static-metadata', type=Path, default=BASE / 'reference/model/audio-semantics.json')
    parser.add_argument('--source-wav', type=Path, default=BASE / 'reference/original/audio/bgm/BGM01.wav')
    parser.add_argument('--output', type=Path, default=BASE / 'reference/model/audio-runtime-verification.json')
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    if args.self_test:
        self_test()
    metadata = json.loads(args.static_metadata.read_text())
    track = next(t for t in metadata['tracks'] if t['logical_name'] == 'BGM01')
    require(digest(args.source_wav) == track['wav']['sha256'], 'Reference WAV hash differs from static audit')
    source_info, source = pcm(args.source_wav, limit_frames=3 * 44100)
    runs = args.run or [DEFAULT_RUNS / 'audio-loop-zero-v1', DEFAULT_RUNS / 'audio-loop-offset-v1']
    results = []
    for run in runs:
        try:
            results.append(analyze_run(run, source, source_info, track, metadata['native_engine']['sha256']))
        except (ValueError, OSError, KeyError, IndexError, wave.Error) as exc:
            results.append({'run_path': relative(run), 'status': 'failed',
                            'runtime_verified_for_tested_range': False, 'error': str(exc)})
    passed = bool(results and all(r['runtime_verified_for_tested_range'] for r in results))
    report = {'schema_version': 1, 'case_id': 'VE-AUDIO-001', 'evidence_mode': 'H',
              'status': 'specified_for_tested_ranges' if passed else 'failed',
              'runtime_verified_for_tested_ranges': passed,
              'full_audio_runtime_parity': False,
              'tool': {'path': relative(Path(__file__)), 'sha256': digest(Path(__file__)),
                       'numpy_version': np.__version__, 'python_version': sys.version.split()[0]},
              'static_metadata': {'path': relative(args.static_metadata), 'sha256': digest(args.static_metadata)},
              'reference_audio': {'path': relative(args.source_wav), 'sha256': digest(args.source_wav),
                                  'pcm_sha256': track['wav']['pcm_sha256'], **source_info},
              'method': {'alignment': 'FFT zero-mean normalized cross-correlation; one unique intro anchor per run',
                         'minimum_template_ncc': MIN_TEMPLATE_NCC, 'minimum_rolling_ncc': MIN_ROLLING_NCC,
                         'no_elastic_alignment': True, 'no_recording_mutation': True},
              'runs': results}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    temporary = args.output.with_suffix(args.output.suffix + '.tmp')
    temporary.write_text(json.dumps(report, ensure_ascii=False, indent=2, allow_nan=False) + '\n', encoding='utf-8')
    temporary.replace(args.output)
    print(json.dumps({'output': relative(args.output), 'status': report['status'],
                      'runs': [{'run': r.get('provenance', {}).get('fixture_id', r.get('run_path')),
                                'status': r['status'], 'checks': r.get('checks'),
                                'offset_seconds': r.get('capture_offset', {}).get('seconds'),
                                'error': r.get('error')} for r in results]}, ensure_ascii=False))
    if not passed:
        raise SystemExit(1)


if __name__ == '__main__':
    main()
