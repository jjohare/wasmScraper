const path = require('path');
const HtmlWebpackPlugin = require('html-webpack-plugin');
const CopyWebpackPlugin = require('copy-webpack-plugin');

const isProduction = process.env.NODE_ENV === 'production';
const outputPath = path.resolve(__dirname, 'dist');

module.exports = {
  mode: isProduction ? 'production' : 'development',

  entry: {
    main: './www/app.js',
  },

  output: {
    path: outputPath,
    filename: '[name].js',
    clean: true,
  },

  plugins: [
    new HtmlWebpackPlugin({
      template: './www/index.html',
      filename: 'index.html',
      inject: 'body'
    }),

    new CopyWebpackPlugin({
      patterns: [
        {
          from: 'pkg/web',
          to: 'pkg',
          noErrorOnMissing: true
        },
        {
          from: 'www/styles.css',
          to: 'styles.css',
          noErrorOnMissing: true
        },
        {
          from: 'www/worker.js',
          to: 'worker.js',
          noErrorOnMissing: true
        }
      ]
    })
  ],

  devServer: {
    static: {
      directory: path.join(__dirname, 'dist')
    },
    compress: true,
    port: 8080,
    hot: true,
    open: true
  },

  devtool: isProduction ? 'source-map' : 'eval-source-map',

  performance: {
    hints: false
  }
};
