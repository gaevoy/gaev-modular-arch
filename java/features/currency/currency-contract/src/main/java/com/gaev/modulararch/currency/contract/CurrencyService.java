package com.gaev.modulararch.currency.contract;

import java.math.BigDecimal;

/**
 * What the Currency feature offers to the rest of the application.
 */
public interface CurrencyService {

    ConversionResult convert(BigDecimal amount, String from, String to);
}
