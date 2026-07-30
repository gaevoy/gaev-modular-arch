package com.gaev.modulararch.dashboard.impl;

import com.gaev.modulararch.currency.contract.ConversionResult;
import com.gaev.modulararch.currency.contract.CurrencyService;
import com.gaev.modulararch.dashboard.contract.DashboardService;
import com.gaev.modulararch.dashboard.contract.DashboardSummary;
import com.gaev.modulararch.user.contract.UserService;

import java.math.BigDecimal;

/**
 * Cross-feature composition through contracts only.
 *
 * <p>The constructor takes {@link UserService} and {@link CurrencyService} — both interfaces from
 * other features' contract modules. This class has no compile-time path to {@code InMemoryUserService}
 * or {@code FixedRateCurrencyService}, and {@code dashboard-impl/pom.xml} makes that a build guarantee.
 */
final class DefaultDashboardService implements DashboardService {

    private final UserService users;
    private final CurrencyService currency;

    DefaultDashboardService(UserService users, CurrencyService currency) {
        this.users = users;
        this.currency = currency;
    }

    @Override
    public DashboardSummary getDashboard() {
        ConversionResult conversion = currency.convert(new BigDecimal("100"), "USD", "EUR");
        String summary = "100 USD = %s EUR (rate %s)".formatted(conversion.result(), conversion.rate());
        return new DashboardSummary(users.listUsers().size(), summary);
    }
}
