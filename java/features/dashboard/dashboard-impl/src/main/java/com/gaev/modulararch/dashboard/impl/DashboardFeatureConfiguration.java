package com.gaev.modulararch.dashboard.impl;

import com.gaev.modulararch.currency.contract.CurrencyService;
import com.gaev.modulararch.dashboard.contract.DashboardService;
import com.gaev.modulararch.user.contract.UserService;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

/**
 * The one public class in this module — the Dashboard feature's registration surface.
 *
 * <p>{@code UserService} and {@code CurrencyService} arrive as method parameters: Spring resolves
 * whatever the User and Currency features registered, and this module never learns their types.
 */
@Configuration(proxyBeanMethods = false)
public class DashboardFeatureConfiguration {

    @Bean
    DashboardService dashboardService(UserService userService, CurrencyService currencyService) {
        return new DefaultDashboardService(userService, currencyService);
    }

    @Bean
    DashboardController dashboardController(DashboardService dashboardService) {
        return new DashboardController(dashboardService);
    }
}
