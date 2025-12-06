// LinkedIn Scraper Web Application
// Main application logic with WASM integration

class LinkedInScraperApp {
    constructor() {
        this.worker = null;
        this.results = [];
        this.isPaused = false;
        this.isRunning = false;
        this.startTime = null;
        this.wasmModule = null;
        this.stats = {
            total: 0,
            completed: 0,
            failed: 0,
            requestsPerMinute: 0
        };

        this.init();
    }

    async init() {
        try {
            await this.initializeWASM();
            this.setupEventListeners();
            this.setupWorker();
            this.log('System initialized successfully', 'success');
        } catch (error) {
            this.showError('Failed to initialize application: ' + error.message);
            this.log('Initialization failed: ' + error.message, 'error');
        }
    }

    async initializeWASM() {
        try {
            // Dynamically import WASM module at runtime (not bundled by webpack)
            const wasmModule = await import('./pkg/linkedin_scraper.js');
            await wasmModule.default();
            this.wasmModule = wasmModule;
            this.log('WASM module loaded successfully', 'info');
        } catch (error) {
            this.log('WASM module failed to load, using fallback: ' + error.message, 'warning');
        } finally {
            document.getElementById('wasmLoader').classList.add('hidden');
        }
    }

    setupWorker() {
        this.worker = new Worker('worker.js');

        this.worker.onmessage = (event) => {
            const { type, data } = event.data;

            switch (type) {
                case 'progress':
                    this.updateProgress(data);
                    break;
                case 'result':
                    this.addResult(data);
                    break;
                case 'complete':
                    this.handleComplete(data);
                    break;
                case 'error':
                    this.handleError(data);
                    break;
                case 'log':
                    this.log(data.message, data.level);
                    break;
            }
        };

        this.worker.onerror = (error) => {
            this.log('Worker error: ' + error.message, 'error');
            this.showError('Worker error: ' + error.message);
        };
    }

    setupEventListeners() {
        // URL input counter
        const urlInput = document.getElementById('profileUrls');
        urlInput.addEventListener('input', () => {
            const urls = this.getUrls();
            document.getElementById('urlCount').textContent = `${urls.length} URLs`;
        });

        // Control buttons
        document.getElementById('startBtn').addEventListener('click', () => this.start());
        document.getElementById('pauseBtn').addEventListener('click', () => this.pause());
        document.getElementById('stopBtn').addEventListener('click', () => this.stop());
        document.getElementById('clearBtn').addEventListener('click', () => this.clearResults());

        // Export buttons
        document.getElementById('exportJsonBtn').addEventListener('click', () => this.exportJSON());
        document.getElementById('exportCsvBtn').addEventListener('click', () => this.exportCSV());

        // Filter inputs
        document.getElementById('searchFilter').addEventListener('input', () => this.filterResults());
        document.getElementById('statusFilter').addEventListener('change', () => this.filterResults());

        // Log controls
        document.getElementById('clearLogBtn').addEventListener('click', () => this.clearLog());

        // Modal controls
        document.getElementById('modalCloseBtn').addEventListener('click', () => this.hideError());
        document.getElementById('modalOkBtn').addEventListener('click', () => this.hideError());
    }

    getUrls() {
        const text = document.getElementById('profileUrls').value;
        return text
            .split('\n')
            .map(url => url.trim())
            .filter(url => url && url.startsWith('http'));
    }

    getConfig() {
        return {
            urls: this.getUrls(),
            rateLimit: parseInt(document.getElementById('rateLimit').value),
            retryAttempts: parseInt(document.getElementById('retryAttempts').value),
            timeout: parseInt(document.getElementById('timeout').value) * 1000,
            respectRobots: document.getElementById('respectRobots').checked,
            useCache: document.getElementById('useCache').checked
        };
    }

    start() {
        const config = this.getConfig();

        if (config.urls.length === 0) {
            this.showError('Please enter at least one LinkedIn profile URL');
            return;
        }

        this.isRunning = true;
        this.isPaused = false;
        this.startTime = Date.now();
        this.stats.total = config.urls.length;
        this.stats.completed = 0;
        this.stats.failed = 0;

        this.updateUI();
        this.log(`Starting scrape of ${config.urls.length} profiles`, 'info');

        this.worker.postMessage({
            type: 'start',
            config: config
        });

        // Update buttons
        document.getElementById('startBtn').disabled = true;
        document.getElementById('pauseBtn').disabled = false;
        document.getElementById('stopBtn').disabled = false;
    }

    pause() {
        if (this.isPaused) {
            this.isPaused = false;
            document.getElementById('pauseBtn').innerHTML = '<span class="btn-icon">⏸</span> Pause';
            this.worker.postMessage({ type: 'resume' });
            this.log('Scraping resumed', 'info');
        } else {
            this.isPaused = true;
            document.getElementById('pauseBtn').innerHTML = '<span class="btn-icon">▶</span> Resume';
            this.worker.postMessage({ type: 'pause' });
            this.log('Scraping paused', 'warning');
        }
    }

    stop() {
        this.isRunning = false;
        this.isPaused = false;

        this.worker.postMessage({ type: 'stop' });
        this.log('Scraping stopped by user', 'warning');

        this.resetButtons();
        this.updateStatusMessage('Stopped by user');
    }

    clearResults() {
        if (this.isRunning) {
            if (!confirm('Scraping is in progress. Are you sure you want to clear results?')) {
                return;
            }
        }

        this.results = [];
        this.stats = {
            total: 0,
            completed: 0,
            failed: 0,
            requestsPerMinute: 0
        };

        this.renderResults();
        this.updateUI();
        this.log('Results cleared', 'info');
    }

    clearLog() {
        document.getElementById('logContainer').innerHTML = '';
        this.log('Log cleared', 'info');
    }

    addResult(result) {
        this.results.push(result);

        if (result.status === 'success') {
            this.stats.completed++;
            this.log(`✓ Successfully scraped: ${result.data.name || result.url}`, 'success');
        } else {
            this.stats.failed++;
            this.log(`✗ Failed to scrape: ${result.url} - ${result.error}`, 'error');
        }

        this.renderResults();
        this.updateUI();

        // Enable export buttons
        document.getElementById('exportJsonBtn').disabled = false;
        document.getElementById('exportCsvBtn').disabled = false;
    }

    updateProgress(data) {
        const percentage = (data.completed / data.total) * 100;

        document.getElementById('progressFill').style.width = `${percentage}%`;
        document.getElementById('progressText').textContent = `${percentage.toFixed(1)}%`;

        this.stats.requestsPerMinute = data.rate || 0;
        this.updateUI();

        if (data.currentUrl) {
            this.updateStatusMessage(`Processing: ${data.currentUrl}`);
        }

        if (data.estimatedTime) {
            const minutes = Math.floor(data.estimatedTime / 60);
            const seconds = data.estimatedTime % 60;
            document.getElementById('timeEstimate').textContent =
                `Estimated time remaining: ${minutes}m ${seconds}s`;
        }
    }

    handleComplete(data) {
        this.isRunning = false;
        this.resetButtons();

        const duration = Math.floor((Date.now() - this.startTime) / 1000);
        const minutes = Math.floor(duration / 60);
        const seconds = duration % 60;

        this.log(
            `✓ Scraping completed! ${this.stats.completed} successful, ${this.stats.failed} failed (${minutes}m ${seconds}s)`,
            'success'
        );

        this.updateStatusMessage(`Completed: ${this.stats.completed} profiles scraped`);
        document.getElementById('timeEstimate').textContent = `Completed in ${minutes}m ${seconds}s`;
    }

    handleError(data) {
        this.log(`Error: ${data.message}`, 'error');
        this.showError(data.message);
    }

    renderResults() {
        const container = document.getElementById('resultsContainer');
        const searchTerm = document.getElementById('searchFilter').value.toLowerCase();
        const statusFilter = document.getElementById('statusFilter').value;

        const filteredResults = this.results.filter(result => {
            const matchesSearch = !searchTerm ||
                JSON.stringify(result).toLowerCase().includes(searchTerm);
            const matchesStatus = statusFilter === 'all' || result.status === statusFilter;
            return matchesSearch && matchesStatus;
        });

        if (filteredResults.length === 0) {
            container.innerHTML = `
                <div class="empty-state">
                    <div class="empty-icon">📋</div>
                    <p>No results match your filters.</p>
                </div>
            `;
            return;
        }

        container.innerHTML = filteredResults.map((result, index) => {
            const statusClass = `status-${result.status}`;

            if (result.status === 'success' && result.data) {
                return `
                    <div class="result-item" data-index="${index}">
                        <div class="result-header">
                            <div class="result-name">${result.data.name || 'Unknown'}</div>
                            <span class="result-status ${statusClass}">Success</span>
                        </div>
                        <div class="result-details">
                            ${result.data.headline ? `
                                <div class="result-detail">
                                    <span class="result-label">Headline:</span>
                                    <span>${result.data.headline}</span>
                                </div>
                            ` : ''}
                            ${result.data.location ? `
                                <div class="result-detail">
                                    <span class="result-label">Location:</span>
                                    <span>${result.data.location}</span>
                                </div>
                            ` : ''}
                            ${result.data.connections ? `
                                <div class="result-detail">
                                    <span class="result-label">Connections:</span>
                                    <span>${result.data.connections}</span>
                                </div>
                            ` : ''}
                            <div class="result-detail">
                                <span class="result-label">URL:</span>
                                <span><a href="${result.url}" target="_blank">${result.url}</a></span>
                            </div>
                            <div class="result-detail">
                                <span class="result-label">Scraped:</span>
                                <span>${new Date(result.timestamp).toLocaleString()}</span>
                            </div>
                        </div>
                        <div class="result-actions">
                            <button class="btn btn-small btn-outline" onclick="app.viewJSON(${index})">
                                View JSON
                            </button>
                        </div>
                    </div>
                `;
            } else {
                return `
                    <div class="result-item" data-index="${index}">
                        <div class="result-header">
                            <div class="result-name">${result.url}</div>
                            <span class="result-status ${statusClass}">Failed</span>
                        </div>
                        <div class="result-details">
                            <div class="result-detail">
                                <span class="result-label">Error:</span>
                                <span style="color: var(--danger-color)">${result.error || 'Unknown error'}</span>
                            </div>
                            <div class="result-detail">
                                <span class="result-label">Timestamp:</span>
                                <span>${new Date(result.timestamp).toLocaleString()}</span>
                            </div>
                        </div>
                    </div>
                `;
            }
        }).join('');
    }

    filterResults() {
        this.renderResults();
    }

    updateUI() {
        document.getElementById('totalProfiles').textContent = this.stats.total;
        document.getElementById('completedProfiles').textContent = this.stats.completed;
        document.getElementById('failedProfiles').textContent = this.stats.failed;
        document.getElementById('currentRate').textContent =
            `${this.stats.requestsPerMinute.toFixed(1)}/min`;
    }

    updateStatusMessage(message) {
        document.getElementById('statusMessage').textContent = message;
    }

    resetButtons() {
        document.getElementById('startBtn').disabled = false;
        document.getElementById('pauseBtn').disabled = true;
        document.getElementById('pauseBtn').innerHTML = '<span class="btn-icon">⏸</span> Pause';
        document.getElementById('stopBtn').disabled = true;
    }

    log(message, level = 'info') {
        const container = document.getElementById('logContainer');
        const time = new Date().toLocaleTimeString();
        const entry = document.createElement('div');
        entry.className = `log-entry log-${level}`;
        entry.innerHTML = `
            <span class="log-time">[${time}]</span>
            <span class="log-message">${message}</span>
        `;
        container.appendChild(entry);
        container.scrollTop = container.scrollHeight;
    }

    showError(message) {
        document.getElementById('errorModalBody').textContent = message;
        document.getElementById('errorModal').classList.add('show');
    }

    hideError() {
        document.getElementById('errorModal').classList.remove('show');
    }

    viewJSON(index) {
        const result = this.results[index];
        const jsonWindow = window.open('', '_blank');
        jsonWindow.document.write(`
            <html>
                <head>
                    <title>Profile Data - JSON</title>
                    <style>
                        body {
                            font-family: monospace;
                            padding: 20px;
                            background: #1e1e1e;
                            color: #d4d4d4;
                        }
                        pre {
                            white-space: pre-wrap;
                            word-wrap: break-word;
                        }
                    </style>
                </head>
                <body>
                    <pre>${JSON.stringify(result, null, 2)}</pre>
                </body>
            </html>
        `);
    }

    exportJSON() {
        const dataStr = JSON.stringify(this.results, null, 2);
        const blob = new Blob([dataStr], { type: 'application/json' });
        this.downloadFile(blob, `linkedin-profiles-${Date.now()}.json`);
        this.log('Exported results to JSON', 'success');
    }

    exportCSV() {
        const headers = ['URL', 'Status', 'Name', 'Headline', 'Location', 'Connections', 'Timestamp'];
        const rows = this.results.map(result => {
            if (result.status === 'success' && result.data) {
                return [
                    result.url,
                    result.status,
                    result.data.name || '',
                    result.data.headline || '',
                    result.data.location || '',
                    result.data.connections || '',
                    new Date(result.timestamp).toISOString()
                ];
            } else {
                return [
                    result.url,
                    result.status,
                    '',
                    '',
                    '',
                    '',
                    new Date(result.timestamp).toISOString()
                ];
            }
        });

        const csvContent = [
            headers.join(','),
            ...rows.map(row => row.map(cell => `"${cell}"`).join(','))
        ].join('\n');

        const blob = new Blob([csvContent], { type: 'text/csv' });
        this.downloadFile(blob, `linkedin-profiles-${Date.now()}.csv`);
        this.log('Exported results to CSV', 'success');
    }

    downloadFile(blob, filename) {
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = filename;
        document.body.appendChild(a);
        a.click();
        document.body.removeChild(a);
        URL.revokeObjectURL(url);
    }
}

// Initialize application
const app = new LinkedInScraperApp();

// Make app globally available for inline event handlers
window.app = app;
