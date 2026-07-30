package com.gaev.modulararch.currency.impl;

import com.gaev.modulararch.currency.contract.ConversionResult;
import com.gaev.modulararch.currency.contract.CurrencyService;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.Locale;
import java.util.Map;

/**
 * Package-private on purpose: outside this package the only visible type is {@link CurrencyService}.
 * Registered as a bean by {@link CurrencyFeatureConfiguration}.
 */
final class FixedRateCurrencyService implements CurrencyService {

    private record CurrencyPair(String from, String to) {
    }

    private static final Map<CurrencyPair, BigDecimal> RATES = Map.of(
            new CurrencyPair("USD", "EUR"), new BigDecimal("0.92"),
            new CurrencyPair("EUR", "USD"), new BigDecimal("1.09"),
            new CurrencyPair("USD", "GBP"), new BigDecimal("0.79"),
            new CurrencyPair("GBP", "USD"), new BigDecimal("1.27"),
            new CurrencyPair("EUR", "GBP"), new BigDecimal("0.86"),
            new CurrencyPair("GBP", "EUR"), new BigDecimal("1.16"));

    @Override
    public ConversionResult convert(BigDecimal amount, String from, String to) {
        if (from.equalsIgnoreCase(to)) {
            return new ConversionResult(amount, from, to, amount, BigDecimal.ONE);
        }

        CurrencyPair pair = new CurrencyPair(from.toUpperCase(Locale.ROOT), to.toUpperCase(Locale.ROOT));
        BigDecimal rate = RATES.get(pair);
        if (rate == null) {
            throw new IllegalArgumentException("No rate for %s->%s".formatted(from, to));
        }

        BigDecimal result = amount.multiply(rate).setScale(2, RoundingMode.HALF_UP);
        return new ConversionResult(amount, from, to, result, rate);
    }
}
