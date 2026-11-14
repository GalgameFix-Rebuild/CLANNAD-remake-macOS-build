#!/usr/bin/env python3
"""Bounded verification of the original engine's repeated same-track play probe.

Reads the immutable input/capture evidence. A position-register observation is
kept separate from strict recording acceptance; no elastic alignment is used.
"""
from __future__ import annotations
import argparse
import json
from pathlib import Path
import re
from verify_audio_probe import BASE, NCCMatcher, digest, pcm, require, rolling_checks


def checked_run(run: Path, expect_audio: bool) -> tuple[dict,dict,dict,str]:
    manifest = json.loads((run/'manifest.json').read_text())
    result = json.loads((run/'result.json').read_text())
    require(manifest['evidence_mode']=='H' and manifest['audio_requested']==expect_audio, 'Unexpected H fixture mode')
    require(manifest.get('original_inputs_unchanged') is True and
            manifest['original_hashes_before']==manifest['original_hashes_after'], 'Original inputs changed')
    for key, expected in manifest['inputs'].items():
        require(digest(run/key)==expected, 'Fixture input changed: '+key)
    for key, expected in manifest['input_snapshot'].items():
        require(digest(run/key)==expected, 'Input snapshot changed: '+key)
    marker=manifest['complete_marker']
    require(result['status']=='complete_marker_observed' and
            result[marker['bank']][marker['index']]==marker['value'], 'Missing completion marker')
    require(digest(run/'global.sav')==result['global_sha256'], 'Archived native global save changed')
    report=json.loads((BASE/'reference/model/audio-semantics.json').read_text())
    track=next(t for t in report['tracks'] if t['logical_name']=='BGM10B')
    require(manifest['original_hashes_before']['SiglusEngine_Steam.exe']==report['native_engine']['sha256'],
            'Different native engine')
    require(digest(run/'game/bgm/BGM10B.nwa')==track['nwa']['sha256'], 'Runtime BGM10B changed')
    config=(run/'source/Gameexe.ini').read_text(encoding='utf-8-sig')
    require(track['source']['text'] in config, 'Original BGM10B range not retained')
    source=(run/'source/probe.ss').read_text()
    require('syscom.set_bgmfade_onoff(0)' in source, 'Ducking not fixed')
    return manifest,result,track,source


def analyze(run: Path) -> dict:
    manifest,result,track,source=checked_run(run,True)
    require(re.findall(r'bgm\.play\("(\w+)"\)',source)==['BGM10B','BGM10B'], 'Unexpected play calls')
    require(re.findall(r'timewait\((\d+)\)',source)==['500','2000','2000'], 'Unexpected waits')
    require(source.count('bgm.stop(0)')==1 and 'start_pos' not in source, 'Unexpected stop/start override')
    positions=result['Z'][1800:1804]
    position_preserved=positions[1]>0 and positions[1]==positions[2] and positions[3]>positions[2]
    ref=BASE/'reference/original/audio/bgm/BGM10B.wav'
    require(digest(ref)==track['wav']['sha256'], 'Reference BGM10B PCM changed')
    capture_path=run/'audio.wav'
    before=digest(capture_path)
    source_info,samples=pcm(ref,44100*6)
    info,capture=pcm(capture_path)
    require(source_info['sample_rate_hz']==info['sample_rate_hz']==44100, 'Changed capture rate')
    matcher=NCCMatcher(capture,44100)
    templates=[]
    # Half-second windows use the existing audio verifier's fixed 0.985 gate.
    # Short-window positions are retained diagnostically, never substituted for
    # the stricter window to turn an interrupted recording into a pass.
    for width,times in [(.5,[0,.5,1,1.5,2,2.5,3,3.5,4]),(.1,[i/10 for i in range(30)])]:
        for t in times:
            scores=matcher.score(samples[round(t*44100):round((t+width)*44100)])
            best=matcher.best(scores)
            templates.append(dict(source_seconds=t,duration_seconds=width,best=best,
                implied_offset_seconds=best['capture_seconds']-t,strong_peaks=matcher.peaks(scores)))
    anchor=templates[0]['best']
    recording_accepted=False
    interior=None
    if anchor['ncc'] is not None and anchor['ncc']>=.985:
        offset=anchor['capture_frame']
        count=round(3.8*44100) # Stop-tail guard is independent of the call semantics.
        if offset+count<=len(capture):
            interior=rolling_checks(samples[:count],capture[offset:offset+count],44100)
            recording_accepted=interior['passed']
    require(digest(capture_path)==before, 'Capture mutated during analysis')
    return dict(schema_version=1,evidence_mode='H',fixture=run.name,
        status='position_preserved_recording_not_accepted' if position_preserved and not recording_accepted else
               'position_and_recording_passed' if position_preserved and recording_accepted else 'unresolved',
        run_path=str(run.relative_to(BASE)),manifest_sha256=digest(run/'manifest.json'),
        result_sha256=digest(run/'result.json'),source_sha256=digest(run/'source/probe.ss'),
        capture_sha256=before,reference_wav_sha256=digest(ref),capture=info,
        original_inputs_unchanged=True,original_bgm_range=track['raw'],
        native_get_play_pos_frames=positions,position_preserved_at_replay=position_preserved,
        recording_accepted=recording_accepted,recording_gate_ncc=.985,
        half_second_intro_anchor=anchor,interior=interior,templates=templates,
        conclusion='The tested native bgm.play(BGM10B) retains its positive get_play_pos immediately across the repeated call, and the final position advances. Recording continuity/timing is a separate acceptance result.',
        limitations=['One isolated H invocation on the fixed EXE and original BGM10B range; not a natural scene N observation.',
                     'No conclusion about fade, loop, seeking, or other tracks from the position-register result.',
                     'A recording failing the fixed NCC gate cannot prove uninterrupted PCM or the 2000ms call/output timing.'])


def analyze_fade(run: Path) -> dict:
    manifest,result,track,source=checked_run(run,False)
    require(re.findall(r'bgm\.play\("(\w+)"\)',source)==['BGM10B']*3, 'Unexpected play calls')
    require(re.findall(r'timewait\((\d+)\)',source)==['500','2000','200','1500','1500','1000'], 'Unexpected waits')
    require(source.count('bgm.stop(1000)')==2 and source.count('bgm.stop(0)')==1, 'Unexpected stop calls')
    positions=result['Z'][1800:1807]
    in_flight=positions[0]>0 and positions[1]>positions[0] and positions[2]==0 and positions[3]>0
    after_stop=positions[4]==0 and positions[5]==0 and positions[6]>0
    return dict(schema_version=1,evidence_mode='H',fixture=run.name,
        status='position_getter_passed' if in_flight and after_stop else 'unresolved',
        run_path=str(run.relative_to(BASE)),manifest_sha256=digest(run/'manifest.json'),
        result_sha256=digest(run/'result.json'),source_sha256=digest(run/'source/probe.ss'),
        original_inputs_unchanged=True,original_bgm_range=track['raw'],audio_capture_requested=False,
        native_get_play_pos_frames=positions,
        replay_during_stop_fade_restarts_position=in_flight,
        replay_after_completed_stop_starts_from_zero=after_stop,
        stages=['before stop(1000)','200ms after stop; before same-track play',
                'immediately after same-track play','1500ms after replay',
                '1500ms after second stop(1000); before play','immediately after play',
                '1000ms after final play'],
        conclusion='On this fixed engine and original BGM10B, replay during the tested in-flight stop resets the position to zero and it advances again. After completed stop, position is zero and a new play advances from zero.',
        limitations=['H position-getter observation only; no recording was requested for this variant.',
                     'Requested script waits identify ordering; they are not a PCM-device timing or fade-curve measurement.',
                     'Does not generalize to other tracks, play with fade parameters, seek, or natural-scene output.'])


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('run',type=Path)
    parser.add_argument('--fade',action='store_true',help='Verify the stop-in-progress/completed position variant (no capture).')
    args=parser.parse_args()
    run=args.run.resolve()
    report=analyze_fade(run) if args.fade else analyze(run)
    (run/'analysis.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    keys=['status','native_get_play_pos_frames']+(['replay_during_stop_fade_restarts_position',
        'replay_after_completed_stop_starts_from_zero'] if args.fade else
        ['position_preserved_at_replay','recording_accepted','half_second_intro_anchor'])
    print(json.dumps({k:report[k] for k in keys},indent=2))


if __name__=='__main__':main()
