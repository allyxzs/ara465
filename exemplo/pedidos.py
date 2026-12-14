from datetime import datetime, timedelta
import time


def criado_em():
    return datetime.now()


def vencimento(txt):
    return datetime.strptime(txt, "%d/%m/%Y")


def amanha(base):
    return base + timedelta(hours=24)


def carimbo_ms():
    return int(time.time() * 1000)


def expira_em():
    return datetime.utcnow()


def formata(dt):
    return dt.strftime("%Y-%m-%dT%H:%M:%S")
