package main

import "time"

func carimbo() string { return time.Now().Format("2006-01-02 15:04:05") }
func amanha(t time.Time) time.Time { return t.Add(24 * time.Hour) }
func epoch() int64 { return time.Now().UTC().Unix() }
