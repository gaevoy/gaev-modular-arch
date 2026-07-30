package com.gaev.modulararch.currency.contract;

import java.math.BigDecimal;

public record ConversionResult(BigDecimal amount, String from, String to, BigDecimal result, BigDecimal rate) {
}
