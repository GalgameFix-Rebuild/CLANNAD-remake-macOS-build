"""Stable chapter-day ordinals: April 14 is 14, May 1 is 31.

Keep the exported April route keys and save witnesses intact across months.
"""
import re
from datetime import date, timedelta

ORIGIN = date(2003, 4, 1)

def ordinal(month, day):
    return (date(2003, month, day) - ORIGIN).days + 1

def month_day(day):
    value = ORIGIN + timedelta(days=day - 1)
    return value.month, value.day

def date_id(day):
    month, day = month_day(day)
    return f'{month:02d}{day:02d}'

def label(day):
    month, day = month_day(day)
    return f'{month}月{day}日'

def parse_label(text):
    match = re.search(r'(\d+)月(\d+)日', text)
    assert match, text
    return ordinal(*map(int, match.groups()))

def parse_id(text):
    return ordinal(int(text[:2]), int(text[2:]))


def review_key(route):
    """A separately entered story phase never borrows a school-calendar date."""
    return route.get('chapter_key') or date_id(route['day'])
