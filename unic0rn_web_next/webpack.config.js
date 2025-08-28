const path = require('path');
const MiniCssExtractPlugin = require('mini-css-extract-plugin');
const CopyWebpackPlugin = require('copy-webpack-plugin');

module.exports = {
  mode: 'production',
  entry: './vendor-entry.js',
  output: {
    path: path.resolve(__dirname, 'vendor'),
    filename: 'vendor-bundle.js',
    library: {
      name: 'VendorLibs',
      type: 'window',
    },
  },
  module: {
    rules: [
      {
        test: /\.css$/,
        use: [MiniCssExtractPlugin.loader, 'css-loader'],
      },
      {
        test: /\.(woff|woff2|eot|ttf|otf)$/,
        type: 'asset/resource',
        generator: {
          filename: 'fonts/[name][ext]'
        }
      },
    ],
  },
  plugins: [
    new MiniCssExtractPlugin({
      filename: 'vendor-bundle.css',
    }),
    new CopyWebpackPlugin({
      patterns: [
        { 
          from: 'node_modules/bootstrap-icons/font/fonts',
          to: 'fonts'
        },
      ],
    }),
  ],
};