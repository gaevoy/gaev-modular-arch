package com.gaev.modulararch.dashboard.impl;

import com.gaev.modulararch.dashboard.contract.DashboardService;
import com.gaev.modulararch.dashboard.contract.DashboardSummary;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

/**
 * Package-private, like the service. Declared as a bean by {@link DashboardFeatureConfiguration}
 * rather than found by component scan, so the host stays the single wiring point.
 */
@RestController
@RequestMapping("/dashboard")
final class DashboardController {

    private final DashboardService dashboard;

    DashboardController(DashboardService dashboard) {
        this.dashboard = dashboard;
    }

    @GetMapping
    DashboardSummary get() {
        return dashboard.getDashboard();
    }
}
