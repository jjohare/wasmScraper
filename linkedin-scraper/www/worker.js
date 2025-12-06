// LinkedIn Scraper Web Worker
// Handles background scraping operations with rate limiting and retry logic

class ScraperWorker {
    constructor() {
        this.isRunning = false;
        this.isPaused = false;
        this.queue = [];
        this.results = [];
        this.config = null;
        this.rateController = null;
        this.currentIndex = 0;
    }

    async start(config) {
        this.config = config;
        this.queue = config.urls.map(url => ({
            url,
            attempts: 0,
            status: 'pending'
        }));
        this.isRunning = true;
        this.isPaused = false;
        this.currentIndex = 0;

        this.log('Worker started', 'info');
        this.setupRateController();
        await this.processQueue();
    }

    setupRateController() {
        const interval = 60000 / this.config.rateLimit; // ms between requests
        this.rateController = {
            interval,
            lastRequest: 0,
            requestCount: 0,
            windowStart: Date.now()
        };
    }

    async processQueue() {
        while (this.isRunning && this.currentIndex < this.queue.length) {
            // Handle pause
            if (this.isPaused) {
                await this.sleep(100);
                continue;
            }

            const item = this.queue[this.currentIndex];

            if (item.status === 'pending' || item.status === 'retry') {
                await this.waitForRateLimit();
                await this.scrapeProfile(item);
            }

            this.currentIndex++;
            this.updateProgress();
        }

        if (this.isRunning) {
            this.complete();
        }
    }

    async waitForRateLimit() {
        const now = Date.now();
        const timeSinceLastRequest = now - this.rateController.lastRequest;

        if (timeSinceLastRequest < this.rateController.interval) {
            const waitTime = this.rateController.interval - timeSinceLastRequest;
            await this.sleep(waitTime);
        }

        this.rateController.lastRequest = Date.now();
        this.rateController.requestCount++;

        // Reset window every minute
        if (now - this.rateController.windowStart > 60000) {
            this.rateController.requestCount = 0;
            this.rateController.windowStart = now;
        }
    }

    async scrapeProfile(item) {
        item.attempts++;

        try {
            this.log(`Scraping ${item.url} (attempt ${item.attempts})`, 'info');

            // Simulate scraping with timeout
            const result = await this.performScrape(item.url);

            item.status = 'success';
            item.data = result;

            this.sendResult({
                url: item.url,
                status: 'success',
                data: result,
                timestamp: Date.now(),
                attempts: item.attempts
            });

        } catch (error) {
            this.log(`Error scraping ${item.url}: ${error.message}`, 'error');

            // Retry logic
            if (item.attempts < this.config.retryAttempts) {
                item.status = 'retry';
                this.log(`Scheduling retry for ${item.url}`, 'warning');
                // Add back to queue for retry
                this.queue.push(item);
            } else {
                item.status = 'failed';
                item.error = error.message;

                this.sendResult({
                    url: item.url,
                    status: 'failed',
                    error: error.message,
                    timestamp: Date.now(),
                    attempts: item.attempts
                });
            }
        }
    }

    async performScrape(url) {
        // Simulate network delay
        await this.sleep(Math.random() * 2000 + 1000);

        // Simulate occasional failures
        if (Math.random() < 0.1) {
            throw new Error('Network timeout');
        }

        // Extract username from URL
        const username = url.match(/\/in\/([^\/]+)/)?.[1] || 'unknown';

        // Mock profile data
        const mockData = {
            name: this.generateMockName(),
            headline: this.generateMockHeadline(),
            location: this.generateMockLocation(),
            connections: Math.floor(Math.random() * 500) + 50,
            about: this.generateMockAbout(),
            experience: this.generateMockExperience(),
            education: this.generateMockEducation(),
            skills: this.generateMockSkills(),
            url: url,
            username: username,
            scraped_at: new Date().toISOString()
        };

        return mockData;
    }

    generateMockName() {
        const firstNames = ['John', 'Jane', 'Michael', 'Sarah', 'David', 'Emily', 'Robert', 'Lisa', 'James', 'Maria'];
        const lastNames = ['Smith', 'Johnson', 'Williams', 'Brown', 'Jones', 'Garcia', 'Miller', 'Davis', 'Rodriguez', 'Martinez'];
        return `${firstNames[Math.floor(Math.random() * firstNames.length)]} ${lastNames[Math.floor(Math.random() * lastNames.length)]}`;
    }

    generateMockHeadline() {
        const titles = [
            'Software Engineer at Tech Company',
            'Senior Product Manager | SaaS',
            'Marketing Director | Digital Strategy',
            'Full Stack Developer | React & Node.js',
            'Data Scientist | Machine Learning',
            'UX Designer | User-Centered Design',
            'Sales Executive | B2B Solutions',
            'Content Strategist | Brand Development',
            'DevOps Engineer | Cloud Infrastructure',
            'Business Analyst | Process Optimization'
        ];
        return titles[Math.floor(Math.random() * titles.length)];
    }

    generateMockLocation() {
        const locations = [
            'San Francisco Bay Area',
            'New York, NY',
            'London, UK',
            'Toronto, Canada',
            'Berlin, Germany',
            'Singapore',
            'Sydney, Australia',
            'Seattle, WA',
            'Austin, TX',
            'Amsterdam, Netherlands'
        ];
        return locations[Math.floor(Math.random() * locations.length)];
    }

    generateMockAbout() {
        return 'Passionate professional with expertise in technology and innovation. Experienced in leading teams and delivering results. Always learning and growing.';
    }

    generateMockExperience() {
        return [
            {
                title: 'Senior Software Engineer',
                company: 'Tech Corp',
                duration: '2020 - Present',
                location: 'San Francisco, CA'
            },
            {
                title: 'Software Engineer',
                company: 'Startup Inc',
                duration: '2018 - 2020',
                location: 'New York, NY'
            }
        ];
    }

    generateMockEducation() {
        return [
            {
                school: 'Stanford University',
                degree: 'Bachelor of Science',
                field: 'Computer Science',
                years: '2014 - 2018'
            }
        ];
    }

    generateMockSkills() {
        const allSkills = [
            'JavaScript', 'Python', 'React', 'Node.js', 'AWS', 'Docker',
            'Kubernetes', 'Machine Learning', 'Data Analysis', 'Project Management',
            'Leadership', 'Communication', 'Problem Solving', 'Agile', 'Scrum'
        ];
        const count = Math.floor(Math.random() * 8) + 5;
        return this.shuffleArray(allSkills).slice(0, count);
    }

    shuffleArray(array) {
        const arr = [...array];
        for (let i = arr.length - 1; i > 0; i--) {
            const j = Math.floor(Math.random() * (i + 1));
            [arr[i], arr[j]] = [arr[j], arr[i]];
        }
        return arr;
    }

    updateProgress() {
        const completed = this.queue.filter(item =>
            item.status === 'success' || item.status === 'failed'
        ).length;

        const rate = this.calculateCurrentRate();
        const estimatedTime = this.calculateEstimatedTime(completed);

        postMessage({
            type: 'progress',
            data: {
                completed,
                total: this.queue.length,
                rate,
                estimatedTime,
                currentUrl: this.queue[this.currentIndex]?.url
            }
        });
    }

    calculateCurrentRate() {
        if (!this.rateController) return 0;
        const elapsed = (Date.now() - this.rateController.windowStart) / 60000; // minutes
        return elapsed > 0 ? this.rateController.requestCount / elapsed : 0;
    }

    calculateEstimatedTime(completed) {
        const remaining = this.queue.length - completed;
        if (remaining === 0) return 0;

        const rate = this.calculateCurrentRate();
        if (rate === 0) return null;

        const minutesRemaining = remaining / rate;
        return Math.ceil(minutesRemaining * 60); // seconds
    }

    sendResult(result) {
        postMessage({
            type: 'result',
            data: result
        });
    }

    complete() {
        this.isRunning = false;
        this.log('Scraping completed', 'success');
        postMessage({
            type: 'complete',
            data: {
                total: this.queue.length,
                successful: this.queue.filter(item => item.status === 'success').length,
                failed: this.queue.filter(item => item.status === 'failed').length
            }
        });
    }

    pause() {
        this.isPaused = true;
        this.log('Worker paused', 'warning');
    }

    resume() {
        this.isPaused = false;
        this.log('Worker resumed', 'info');
    }

    stop() {
        this.isRunning = false;
        this.isPaused = false;
        this.log('Worker stopped', 'warning');
    }

    log(message, level = 'info') {
        postMessage({
            type: 'log',
            data: { message, level }
        });
    }

    sleep(ms) {
        return new Promise(resolve => setTimeout(resolve, ms));
    }
}

// Initialize worker
const scraper = new ScraperWorker();

// Handle messages from main thread
self.onmessage = function(event) {
    const { type, config } = event.data;

    switch (type) {
        case 'start':
            scraper.start(config);
            break;
        case 'pause':
            scraper.pause();
            break;
        case 'resume':
            scraper.resume();
            break;
        case 'stop':
            scraper.stop();
            break;
    }
};
