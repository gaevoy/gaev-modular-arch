package com.gaev.modulararch.currency.impl;

import com.gaev.modulararch.currency.contract.ConversionResult;
import com.gaev.modulararch.currency.contract.CurrencyService;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestParam;
import org.springframework.web.bind.annotation.RestController;

import java.math.BigDecimal;

/**
 * Package-private, like the service. Declared as a bean by {@link CurrencyFeatureConfiguration}
 * rather than found by component scan, so the host stays the single wiring point.
 */
@RestController
@RequestMapping("/currency")
final class CurrencyController {

    private final CurrencyService currency;

    CurrencyController(CurrencyService currency) {
        this.currency = currency;
    }

    @GetMapping("/convert")
    ConversionResult convert(@RequestParam BigDecimal amount,
                             @RequestParam String from,
                             @RequestParam String to) {
        return currency.convert(amount, from, to);
    }
}
