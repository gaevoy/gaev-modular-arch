package com.gaev.modulararch.currency.impl;

import com.gaev.modulararch.currency.contract.CurrencyService;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

/**
 * The one public class in this module — the Currency feature's registration surface.
 *
 * <p>The host {@code @Import}s it; nothing else in the application can reach
 * {@code FixedRateCurrencyService} or {@code CurrencyController}, which are package-private.
 */
@Configuration(proxyBeanMethods = false)
public class CurrencyFeatureConfiguration {

    @Bean
    CurrencyService currencyService() {
        return new FixedRateCurrencyService();
    }

    @Bean
    CurrencyController currencyController(CurrencyService currencyService) {
        return new CurrencyController(currencyService);
    }
}
